import { mount } from "svelte";
import App from "./App.svelte";
import "./estilo/tokens.css";
import "./estilo/colores.css";
import "./estilo/base.css";

mount(App, { target: document.getElementById("app")! });
