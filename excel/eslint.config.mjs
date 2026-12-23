import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";

const tools =
  process.env["RICEMATH_JS_TOOLS"] ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");

// One program over the tsconfig files and the tests; test types come from the tools prefix.
const root = import.meta.dirname;
const parsed = ts.getParsedCommandLineOfConfigFile(
  path.join(root, "tsconfig.json"),
  {},
  {
    ...ts.sys,
    onUnRecoverableConfigFileDiagnostic: () => undefined,
  },
);
const tests = ts.sys.readDirectory(path.join(root, "tests"), [".ts"]);
const program = ts.createProgram({
  rootNames: [...(parsed?.fileNames ?? []), ...tests],
  options: {
    ...parsed?.options,
    types: ["node"],
    typeRoots: [path.join(tools, "node_modules", "@types")],
  },
});

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: { parserOptions: { programs: [program] } },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
