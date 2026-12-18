import { mount } from "svelte";
import App from "./App.svelte";
import "./estilo/tokens.css";
import "./estilo/temas.css";
import "./estilo/base.css";

mount(App, { target: document.getElementById("app")! });
