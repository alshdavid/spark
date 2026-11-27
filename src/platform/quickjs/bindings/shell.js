(() => {
  const exec = __shell__;

  class ShellOutput {
    constructor(raw) {
      this.exitCode = raw.exitCode ?? null;
      this.stdout = raw.stdout;
      this.stderr = raw.stderr;
    }
    json() {
      return JSON.parse(this.stdout);
    }
    lines() {
      const lines = this.stdout.split("\n");
      if (lines.at(-1) === "") lines.pop();
      return lines;
    }
  }

  class ShellError extends Error {
    constructor(program, output) {
      const exit =
        output.exitCode === null
          ? "was killed by a signal"
          : `exited with code ${output.exitCode}`;
      const stderr = output.stderr.trim();
      super(`${program} ${exit}${stderr ? `: ${stderr}` : ""}`);
      this.name = "ShellError";
      this.output = output;
    }
  }

  const words = (strings, values) => {
    const args = [];
    let word = null;
    const end = () => {
      if (word !== null) args.push(word);
      word = null;
    };
    strings.forEach((text, index) => {
      for (const char of text) {
        if (/\s/.test(char)) end();
        else word = (word ?? "") + char;
      }
      if (index >= values.length) return;
      const value = values[index];
      if (Array.isArray(value)) {
        end();
        for (const item of value) args.push(String(item));
      } else {
        word = (word ?? "") + String(value);
      }
    });
    end();
    return args;
  };

  const run = async (options, strings, values) => {
    const [program, ...args] = words(strings, values);
    if (program === undefined) throw new TypeError("$ needs a program to run");
    const env = Object.fromEntries(
      Object.entries(options.env ?? {}).map(([name, value]) => [name, String(value)]),
    );
    const cwd = options.cwd === undefined ? null : String(options.cwd);
    const input = options.input === undefined ? null : String(options.input);
    const output = new ShellOutput(await exec(program, args, cwd, env, input));
    if (output.exitCode !== 0 && !options.nothrow) throw new ShellError(program, output);
    return output;
  };

  const shell = (options) =>
    function $(first, ...values) {
      if (Array.isArray(first?.raw)) return run(options, first, values);
      return shell({ ...options, ...first, env: { ...options.env, ...first?.env } });
    };

  globalThis.ShellError = ShellError;
  globalThis.$ = shell({});
})();
