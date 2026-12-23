import { createRequire } from 'node:module';
import path from 'node:path';

const tools = process.env.RICEMATH_JS_TOOLS ?? path.join(process.env.HOME ?? '', '.local/share/ricemath-js-tools');
const require = createRequire(path.join(tools, 'node_modules', 'x.js'));
const tseslint = require('typescript-eslint');

export default tseslint.config(
  { files: ['src/**/*.ts', 'tests/**/*.ts'] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ['tests/*.ts'],
          defaultProject: 'tsconfig.json',
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
