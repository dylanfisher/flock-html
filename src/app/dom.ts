/** The element of index.html with this `id`. */
export function element<T extends HTMLElement>(id: string, type: new () => T): T {
  const found = document.getElementById(id);
  if (!(found instanceof type)) throw new Error(`index.html has no ${type.name} #${id}`);
  return found;
}

/** Has `button` do `act` when it is clicked, by any means. */
export function onClick(button: HTMLButtonElement, act: () => void): void {
  button.addEventListener("click", (event) => {
    act();
    // A button that keeps the focus after a mouse click would take the next Space for itself.
    if (event.detail > 0) button.blur();
  });
}

/** 1500000 as "1.5 million". */
export function countText(count: number): string {
  const [size, unit] = count >= 1e6 ? [1e6, "million"] : [1e3, "thousand"];
  return `${Number((count / size).toFixed(2))} ${unit}`;
}
