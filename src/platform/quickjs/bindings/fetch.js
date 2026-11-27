(() => {
  const send = __fetch__;

  class Headers {
    #items = new Map();

    constructor(init) {
      if (init === undefined || init === null) return;
      const entries =
        init instanceof Headers || Array.isArray(init)
          ? init
          : Object.entries(init);
      for (const [name, value] of entries) this.append(name, value);
    }
    get(name) {
      return this.#items.get(String(name).toLowerCase()) ?? null;
    }
    has(name) {
      return this.#items.has(String(name).toLowerCase());
    }
    set(name, value) {
      this.#items.set(String(name).toLowerCase(), String(value));
    }
    append(name, value) {
      const key = String(name).toLowerCase();
      const current = this.#items.get(key);
      this.#items.set(
        key,
        current === undefined ? String(value) : `${current}, ${value}`,
      );
    }
    delete(name) {
      this.#items.delete(String(name).toLowerCase());
    }
    forEach(callback) {
      for (const [name, value] of this) callback(value, name, this);
    }
    *entries() {
      yield* [...this.#items].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
    }
    *keys() {
      for (const [name] of this) yield name;
    }
    *values() {
      for (const [, value] of this) yield value;
    }
    [Symbol.iterator]() {
      return this.entries();
    }
  }

  class Response {
    #text;
    #body;
    #used = false;

    constructor(raw) {
      this.status = raw.status;
      this.statusText = raw.statusText;
      this.url = raw.url;
      this.redirected = raw.redirected;
      this.headers = new Headers(raw.headers);
      this.#text = raw.text;
      this.#body = raw.body;
    }
    get ok() {
      return this.status >= 200 && this.status < 300;
    }
    get bodyUsed() {
      return this.#used;
    }
    #consume() {
      if (this.#used) throw new TypeError("body has already been read");
      this.#used = true;
    }
    async text() {
      this.#consume();
      return this.#text;
    }
    async json() {
      this.#consume();
      return JSON.parse(this.#text);
    }
    async arrayBuffer() {
      this.#consume();
      return this.#body;
    }
  }

  globalThis.Headers = Headers;
  globalThis.fetch = async (url, init = {}) => {
    const body = init.body ?? null;
    let text = null;
    let bytes = null;
    if (typeof body === "string") text = body;
    else if (body instanceof ArrayBuffer) bytes = Array.from(new Uint8Array(body));
    else if (body instanceof Uint8Array) bytes = Array.from(body);
    else if (body !== null) {
      throw new TypeError("fetch body must be a string, ArrayBuffer or Uint8Array");
    }
    const method = String(init.method ?? "GET").toUpperCase();
    const headers = Object.fromEntries(new Headers(init.headers));
    const redirect = init.redirect ?? "follow";
    return new Response(await send(String(url), method, headers, text, bytes, redirect));
  };
})();
