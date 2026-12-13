import "pretendard/dist/web/variable/pretendardvariable-dynamic-subset.css";
import "./styles/tokens.css";
import "./styles/panel.css";
import "./styles/settings.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { platform } from "./lib/platform";

document.documentElement.dataset.platform = platform;

const app = mount(App, { target: document.getElementById("app")! });

export default app;
