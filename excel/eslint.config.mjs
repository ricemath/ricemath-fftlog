import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";

const tools =
  process.env["RICEMATH_JS_TOOLS"] ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(tools, "package.json"));
const tseslint = require("typescript-eslint");

export default tseslint.config(
  { files: ["src/**/*.ts", "tests/**/*.ts"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ["tests/*.ts"],
          maximumDefaultProjectFileMatchCount_THIS_WILL_SLOW_DOWN_LINTING: 16,
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
