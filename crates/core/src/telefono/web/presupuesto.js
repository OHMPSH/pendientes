// El presupuesto en el teléfono, con las mismas cuentas que la app de la laptop. Montos en centavos.
"use strict";

const sumar = (lista, de) => lista.reduce((n, x) => n + de(x), 0);
const alMes = (s) => Math.round((s.monto / s.cada) * { semana: 52 / 12, mes: 1, anio: 1 / 12 }[s.unidad]);
const TONOS = ["#e08e79", "#b7a6d9", "#c9a9b4", "#9fb4c7", "#d8c3a5", "#8fa9c9", "#a88f9a", "#a3b1c2"];

/** Cuánto del salario le toca a un apartado cada mes. */
function asignado(p, salario, a) {
  if (a.modo === "porcentaje") return Math.round((salario * a.valor) / 100);
  if (a.modo === "monto") return a.valor;
  return a.clase === "suscripciones"
    ? sumar(p.suscripciones.filter((s) => !s.cancelar), alMes)
    : sumar(p.deudas, (x) => Math.min(x.pago, x.saldo));
}
/** Próximo día de pago de una deuda (el último del mes si es más corto). */
function proximoPago(dia) {
  const hoyEs = new Date();
  const en = (m) => {
    const ultimo = new Date(hoyEs.getFullYear(), m + 1, 0).getDate();
    return diaLocal(new Date(hoyEs.getFullYear(), m, Math.min(dia, ultimo)));
  };
  const este = en(hoyEs.getMonth());
  return este >= diaLocal() ? este : en(hoyEs.getMonth() + 1);
}
function frecuencia(s) {
  const [uno, varios] = { semana: ["semana", "semanas"], mes: ["mes", "meses"], anio: ["año", "años"] }[s.unidad];
  return s.cada === 1 ? `Cada ${uno}` : `Cada ${s.cada} ${varios}`;
}

/** El color y el ancho se ponen por código: la página no acepta estilos escritos en el HTML. */
function pintado(e, color, parte) {
  e.style.background = color;
  if (parte !== undefined) e.style.width = `${Math.min(100, Math.max(0, parte * 100))}%`;
  return e;
}
const avance = (valor, de, color) => h("div.avance", { "aria-hidden": "true" }, pintado(h("i"), color, de ? valor / de : 0));
const renglon = (izquierda, derecha, clase) => h(clase || "div.renglon", null, h("span", null, izquierda), h("span", null, derecha));

function presupuesto(d) {
  const p = d.presupuesto;
  const mesEs = diaLocal().slice(0, 7);
  const movs = p.movimientos.filter((m) => m.dia.startsWith(mesEs));
  const de = (tipo) => sumar(movs.filter((m) => m.tipo === tipo), (m) => m.monto);
  const [entro, salio] = [de("ingreso"), de("egreso")];
  const salario = Math.round(p.salario * { semana: 52 / 12, quincena: 2, mes: 1 }[p.cada]);
  const partes = p.apartados.map((a, i) => ({
    a,
    color: TONOS[i % TONOS.length],
    toca: asignado(p, salario, a),
    usado: sumar(movs.filter((m) => m.apartado === a.id), (m) => m.monto),
  }));
  const repartido = sumar(partes, (x) => x.toca);
  const libre = salario - repartido;
  const base = Math.max(salario, repartido);
  const debe = sumar(p.deudas, (x) => x.saldo);
  const cobros = [
    ...p.suscripciones.map((s) => ({ nombre: s.nombre, monto: s.monto, dia: s.proximo, cancelar: s.cancelar })),
    ...p.deudas.filter((x) => x.dia && x.saldo > 0).map((x) => ({ nombre: x.nombre, monto: Math.min(x.pago || x.saldo, x.saldo), dia: proximoPago(x.dia) })),
  ]
    .filter((c) => faltan(c.dia) <= 31)
    .sort((a, b) => a.dia.localeCompare(b.dia));

  const queda = ({ a, toca, usado }) => {
    if (a.clase === "ahorro") return !toca ? "Sin meta" : usado >= toca ? "Meta del mes cumplida" : `Faltan ${dinero(toca - usado)}`;
    if (!toca && !usado) return "Sin cantidad asignada";
    return usado > toca ? h("b.tarde", null, `Te pasaste ${dinero(usado - toca)}`) : `Quedan ${dinero(toca - usado)}`;
  };
  return [
    p.salario
      ? h(
          "section.bloque",
          null,
          h("p.dato", null, libre < 0 ? "Repartiste de más" : "Sin repartir"),
          h(libre < 0 ? "p.grande.tarde" : "p.grande", null, dinero(Math.abs(libre))),
          h("p.dato", null, `de ${dinero(salario)} de salario al mes`),
          h("div.franja", { "aria-hidden": "true" }, ...partes.filter((x) => x.toca).map((x) => pintado(h("i"), x.color, x.toca / base))),
        )
      : h("section", null, vacio("Falta tu salario", "Escríbelo en la app de tu laptop, en Presupuesto, y aquí verás cómo se reparte.")),
    seccion("Este mes", 0, h("div.bloque", null, renglon("Ingresos", dinero(entro)), renglon("Egresos", dinero(salio)), renglon("Diferencia", `${entro < salio ? "−" : ""}${dinero(Math.abs(entro - salio))}`, entro < salio ? "div.renglon.total.tarde" : "div.renglon.total"))),
    partes.length > 0 &&
      seccion("Apartados", 0, lista(partes.map((x) => h("li.apartado", null, renglon(x.a.nombre, [dinero(x.usado), h("small", null, ` de ${dinero(x.toca)}`)]), avance(x.usado, x.toca, x.color), h("p.dato", null, queda(x)))))),
    seccion(
      "Próximos cobros",
      0,
      cobros.length
        ? lista(cobros.map((c) => h("li.fila", null, h("div.abre.sola", null, h("span.titulo", null, c.nombre), h("span.dato", null, c.cancelar ? h("b", null, "Por cancelar · ") : "", h(faltan(c.dia) < 0 ? "span.tarde" : "span", null, cuando(c.dia)))), h("span.monto", null, dinero(c.monto)))))
        : vacio("Nada por cobrar", "No hay cobros en los próximos 31 días."),
    ),
    p.deudas.length > 0 &&
      seccion(
        "Deudas",
        debe ? dinero(debe) : "",
        lista(
          p.deudas.map((x) =>
            h(
              "li.apartado",
              null,
              renglon(x.nombre, x.saldo ? [dinero(x.saldo), h("small", null, ` de ${dinero(x.total)}`)] : "Pagada"),
              avance(x.total - x.saldo, x.total, TONOS[0]),
              x.saldo > 0 && h("p.dato", null, x.pago ? `Pagas ${dinero(x.pago)} al mes` : "Sin pago mensual fijo", x.dia ? `, vence el ${corta(proximoPago(x.dia))}` : ""),
              x.saldo > 0 && h("button.boton", { onclick: () => ir(`abono-${x.id}`) }, "Registrar abono"),
            ),
          ),
        ),
      ),
    seccion("Ahorro", 0, h("div.bloque", null, h("p.dato", null, "Has ahorrado"), h("p.grande", null, dinero(p.ahorrado)))),
    p.suscripciones.length > 0 &&
      seccion(
        "Suscripciones",
        `${dinero(sumar(p.suscripciones.filter((s) => !s.cancelar), alMes))} al mes`,
        lista(p.suscripciones.map((s) => h("li.fila", null, h("div.abre.sola", null, h("span.titulo", null, s.nombre), h("span.dato", null, `${frecuencia(s)} · ${s.cancelar ? "cancélala antes del" : "próximo"} ${corta(s.proximo)}`)), h("span.monto", null, dinero(s.monto))))),
      ),
    movs.length > 0 &&
      seccion(
        "Movimientos del mes",
        0,
        lista(
          movs.map((m) => {
            const a = p.apartados.find((x) => x.id === m.apartado);
            return h("li.fila", null, h("div.abre.sola", null, h("span.titulo", null, m.concepto), h("span.dato", null, corta(m.dia), a && ` · ${a.nombre}`, m.enviando && " · Guardando…")), h("span.monto", null, `${m.tipo === "ingreso" ? "+" : "−"}${dinero(m.monto)}`));
          }),
        ),
      ),
    h("p.dato", null, "Para cambiar tu salario, apartados, suscripciones o deudas, usa la app de tu laptop."),
  ];
}

/** Anotar un gasto, un ingreso o el abono de una deuda. */
function nuevoMovimiento(d, idDeuda) {
  const p = d.presupuesto;
  const deuda = p.deudas.find((x) => x.id === idDeuda);
  const error = h("p.error", { role: "alert", hidden: true });
  const monto = h("input.campo.codigo", { name: "monto", inputmode: "decimal", autocomplete: "off", placeholder: "0", value: deuda ? String(Math.min(deuda.pago || deuda.saldo, deuda.saldo) / 100) : null });
  const concepto = h("input.campo", { name: "concepto", maxlength: 300, autocomplete: "off", enterkeyhint: "done", placeholder: "Por ejemplo, despensa", value: deuda ? `Abono a ${deuda.nombre}` : null });
  const elegir = h("label", null, h("span", null, "Apartado"), h("select.campo", { name: "apartado" }, h("option", { value: "" }, "Sin apartado"), ...p.apartados.filter((a) => a.clase !== "deudas").map((a) => h("option", { value: a.id }, a.nombre))));
  const tipo = (e) => {
    const ingreso = e.target.value === "ingreso";
    elegir.hidden = ingreso;
    // Lo más común es el sueldo: se propone, y se puede cambiar.
    if (ingreso && !concepto.value && !monto.value && p.salario) {
      concepto.value = "Sueldo";
      monto.value = String(p.salario / 100);
    }
  };
  const enviar = (e) => {
    e.preventDefault();
    const f = new FormData(e.target);
    // "1,250.50" y "$ 80" también valen.
    const limpio = f.get("monto").replace(/[$,\s]/g, "");
    const centavos = /^\d{1,9}(\.\d{1,2})?$/.test(limpio) ? Math.round(Number(limpio) * 100) : 0;
    const texto = f.get("concepto").trim();
    const falla = !centavos ? "Escribe una cantidad mayor que cero, por ejemplo 250 o 99.50." : !texto ? "Escribe el concepto." : !f.get("dia") ? "Elige la fecha." : sinRed() ? "Error de red. Espera a que vuelva la conexión y pulsa otra vez." : "";
    error.textContent = falla;
    error.hidden = !falla;
    if (falla) return;
    const gasto = deuda || f.get("tipo") === "egreso";
    atras();
    cambiar({
      tipo: "movimiento_nuevo",
      clase: gasto ? "egreso" : "ingreso",
      monto: centavos,
      concepto: texto,
      dia: f.get("dia"),
      apartado: gasto && !deuda ? Number(f.get("apartado")) || null : null,
      deuda: deuda ? deuda.id : null,
    });
    avisar(deuda ? "Abono registrado" : "Movimiento guardado");
  };
  return [
    volver(),
    h("h1.cabeza", null, deuda ? "Registrar abono" : "Nuevo movimiento"),
    h(
      "form",
      { onsubmit: enviar, novalidate: true },
      !deuda && h("fieldset", null, h("legend", null, "Tipo"), h("div.opciones", { onchange: tipo }, ...[["egreso", "Gasté"], ["ingreso", "Recibí"]].map(([v, t], i) => h("label", null, h("input", { type: "radio", name: "tipo", value: v, checked: i === 0 }), h("span", null, t))))),
      h("label", null, h("span", null, "Cantidad en pesos"), monto),
      h("label", null, h("span", null, "Concepto"), concepto),
      !deuda && elegir,
      h("label", null, h("span", null, "Fecha"), h("input.campo", { name: "dia", type: "date", value: diaLocal() })),
      error,
      h("button.boton.principal.ancho", null, deuda ? "Registrar abono" : "Guardar movimiento"),
    ),
  ];
}
