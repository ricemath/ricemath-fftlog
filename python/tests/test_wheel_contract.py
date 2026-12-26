"""Check the shared workflow contract without network access."""

from __future__ import annotations

import ast
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import types
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYTHON = ROOT / "python"
PACKAGE = "pyrmathfftlog"
NAMES = {
    "linux": "libricemath_fftlog_capi.so",
    "darwin": "libricemath_fftlog_capi.dylib",
    "win32": "ricemath_fftlog_capi.dll",
}


class WheelContract(unittest.TestCase):
    def test_package_data_uses_the_workflow_folder(self) -> None:
        """Given the workflow folder, package discovery includes its library."""
        self.assertTrue((PYTHON / PACKAGE / "__init__.py").is_file())
        config = (PYTHON / "pyproject.toml").read_text()
        self.assertIn('where = ["."]', config)
        self.assertIn('"_lib/*"', config)
        self.assertTrue((PYTHON / PACKAGE / "py.typed").is_file())

    def test_loader_prefers_bundled_library_and_keeps_fallbacks(self) -> None:
        """Given each platform, the bundled file wins before prior fallbacks."""
        source = PYTHON / PACKAGE / "_native.py"
        tree = ast.parse(source.read_text())
        find = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "_find")
        code = compile(ast.Module(body=[find], type_ignores=[]), str(source), "exec")
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder).resolve()
            module = base / "python" / PACKAGE / "_native.py"
            module.parent.mkdir(parents=True)
            for platform, name in NAMES.items():
                with self.subTest(platform=platform):
                    bundled = module.parent / "_lib" / name
                    bundled.parent.mkdir(exist_ok=True)
                    bundled.touch()
                    fallback = base / "target" / "release" / name
                    fallback.parent.mkdir(parents=True, exist_ok=True)
                    fallback.touch()
                    namespace = {
                        "Path": Path, "sys": types.SimpleNamespace(platform=platform),
                        "os": types.SimpleNamespace(environ={"RICEMATH_FFTLOG_LIB": "override"}),
                        "__file__": str(module),
                    }
                    function_code = next(
                        item for item in code.co_consts
                        if isinstance(item, types.CodeType) and item.co_name == "_find"
                    )
                    namespace["_find"] = types.FunctionType(function_code, namespace)
                    self.assertEqual(namespace["_find"](), bundled)
                    bundled.unlink()
                    self.assertEqual(namespace["_find"](), Path("override"))
                    namespace["os"].environ.clear()
                    self.assertEqual(namespace["_find"](), fallback)
                    fallback.unlink()
                    # A temporary folder inside a build tree has ancestors that hold the
                    # real library; the missing-library error only applies without them.
                    if not any((p / "target" / "release" / name).is_file() for p in base.parents):
                        with self.assertRaises(ImportError):
                            namespace["_find"]()

    def test_tracked_files_have_no_build_outputs(self) -> None:
        """Given the tracked paths, no library or build output is present."""
        result = subprocess.run(
            ["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True, timeout=10,
        )
        bad = []
        for name in result.stdout.decode().split("\0"):
            path = Path(name)
            if path.suffix in {".so", ".dylib", ".dll", ".a", ".lib", ".whl", ".o", ".pyc", ".wasm"} or any(
                part in {"target", "build", "dist", "__pycache__"} or part.endswith(".egg-info")
                for part in path.parts
            ):
                bad.append(name)
        self.assertEqual(bad, [])

    def test_wheel_has_one_library_and_calls_it_in_isolation(self) -> None:
        """Given the staged library, an unpacked wheel calls only its own copy."""
        if importlib.util.find_spec("setuptools") is None or importlib.util.find_spec("wheel") is None:
            self.skipTest("offline wheel build needs setuptools and wheel")
        name = NAMES.get(sys.platform, NAMES["linux"])
        library = Path(os.environ.get("RICEMATH_FFTLOG_LIB", ROOT / "target" / "release" / name))
        if not library.is_file():
            self.skipTest("build the C library before the wheel contract test")
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder)
            copied = base / "python"
            shutil.copytree(PYTHON, copied, ignore=shutil.ignore_patterns(
                "_lib", "__pycache__", "build", "dist", "*.egg-info",
            ))
            staged = copied / PACKAGE / "_lib"
            staged.mkdir(parents=True)
            shutil.copy2(library, staged / name)
            wheelhouse = base / "wheels"
            env = os.environ.copy()
            for key in ("RICEMATH_FFTLOG_LIB", "PYTHONPATH", "PYTHONHOME", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH"):
                env.pop(key, None)
            env.update(PIP_NO_INDEX="1", PIP_DISABLE_PIP_VERSION_CHECK="1")
            if importlib.util.find_spec("build") is not None:
                command = [sys.executable, "-m", "build", "--wheel", "--no-isolation", "--outdir", str(wheelhouse)]
            else:
                command = [sys.executable, "-c", (
                    "from setuptools.build_meta import build_wheel; "
                    f"build_wheel({str(wheelhouse)!r})"
                )]
            result = subprocess.run(command, check=False, cwd=copied, env=env, capture_output=True, text=True, timeout=40)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            wheels = list(wheelhouse.glob("*.whl"))
            self.assertEqual(len(wheels), 1)
            unpacked = base / "empty"
            unpacked.mkdir()
            with zipfile.ZipFile(wheels[0]) as wheel:
                libraries = [item for item in wheel.namelist() if Path(item).suffix in {".so", ".dylib", ".dll"}]
                self.assertEqual(libraries, [f"{PACKAGE}/_lib/{name}"])
                wheel.extractall(unpacked)
            shutil.rmtree(copied)
            check = (
                "import sys; from pathlib import Path; sys.path.insert(0, str(Path.cwd())); "
                "import pyrmathfftlog as api; from pyrmathfftlog import _native; "
                "assert Path(api.__file__).resolve().is_relative_to(Path.cwd()); "
                "assert Path(_native._lib._name).resolve().is_relative_to(Path.cwd()); "
                "assert api.hypot(3.0, 4.0) == 5.0"
            )
            result = subprocess.run(
                [sys.executable, "-I", "-c", check], check=False, cwd=unpacked, env=env,
                capture_output=True, text=True, timeout=10,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main(defaultTest=WheelContract.__name__)
