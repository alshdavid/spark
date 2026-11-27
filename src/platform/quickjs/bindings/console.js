(() => {
  function parse_console(...args) {
    const message = [];
    for (const entry of args) {
      if (
        typeof entry === "string" ||
        typeof entry === "boolean" ||
        typeof entry === "number" ||
        typeof entry === "undefined"
      ) {
        message.push(entry);
      } else if (typeof entry === "object") {
        message.push(JSON.stringify(entry, null, 2));
      } else if (typeof entry === "function") {
        message.push("function");
      } else if (typeof entry === "bigint") {
        message.push(`BigInt(${entry.toString()})`);
      } else if (typeof entry === "symbol") {
        message.push(entry.toString());
      }
    }
    return message.join(" ");
  }

  globalThis.console = {
    log(...v) {
      __console_log__(parse_console(...v));
    },
    info(...v) {
      __console_log__(parse_console(...v));
    },
    error(...v) {
      __console_error__(parse_console(...v));
    },
    warn(...v) {
      __console_error__(parse_console(...v));
    },
  };
})();
