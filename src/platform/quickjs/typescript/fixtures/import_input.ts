import type { foo as bar } from './basic_input.ts'

export const foo: typeof bar = 42;
console.log(foo);
