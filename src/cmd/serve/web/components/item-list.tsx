import { h } from "preact";

export type Item = {
  id: string;
  name: string;
  href: string;
};

/** Items one per row, each linking to `href`, or `empty` when there are none. */
export function ItemList({ items, empty }: { items: Item[]; empty: string }) {
  if (items.length === 0) {
    return <p class="item-list-empty">{empty}</p>;
  }
  return (
    <ul class="item-list">
      {items.map((item) => (
        <li key={item.id}>
          <a class="item-row" href={item.href}>
            <span class="item-name">{item.name}</span>
          </a>
        </li>
      ))}
    </ul>
  );
}
