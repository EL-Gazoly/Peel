import { mount } from "svelte";
import App from "./App.svelte";
import Strip from "./Strip.svelte";
import "./fonts/fonts.css";
import "./tokens.css";
import "./app.css";

// Both windows load this page; the strip one is opened with `#strip`.
const strip = location.hash.startsWith("#strip");
// Both sets of styles are always loaded, so the clear window's rules hang on this mark.
if (strip) document.documentElement.classList.add("strip-window");
mount(strip ? Strip : App, { target: document.body });
