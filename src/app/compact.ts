import { element } from "./dom.ts";

/** Whether the page is laid out for a phone or a narrow window, by the media of compact.css. */
export const compact = matchMedia(element("compact", HTMLLinkElement).media);
