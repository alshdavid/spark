import { h } from "preact";
import { Marked } from "marked";

const SAFE_HREF = /^(https?:|mailto:|#|\/(?!\/))/i;

function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

// Rendered text comes from model output, which can repeat anything it read, so raw HTML is shown as
// text and only plain web links are kept.
const marked = new Marked({
  async: false,
  renderer: {
    html({ text, block }) {
      return block
        ? `<pre>${escapeHtml(text.replace(/\n+$/, ""))}</pre>`
        : escapeHtml(text);
    },
    link({ href, tokens }) {
      return SAFE_HREF.test(href) ? false : this.parser.parseInline(tokens);
    },
  },
});

/** `text` rendered as GitHub-flavoured markdown. */
export function Markdown({ text }: { text: string }) {
  return (
    <div
      class="markdown"
      dangerouslySetInnerHTML={{ __html: marked.parse(text, { async: false }) }}
    />
  );
}
