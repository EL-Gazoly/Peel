import { mount } from "svelte";
import App from "./App.svelte";
import Strip from "./Strip.svelte";
import "./fonts/fonts.css";
import "./tokens.css";
import "./app.css";

// Both windows load this page; the strip one is opened with `#strip`.
mount(location.hash.startsWith("#strip") ? Strip : App, { target: document.body });
