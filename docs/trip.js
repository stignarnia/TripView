// Shows a trip that somebody shared with TripView. The address after the # says where it lies: on the server of whoever shared it.
// That part of the address stays in the browser. This page has no server of its own, and sends nothing anywhere but the question for that file and for the map.
import * as maps from "./map/maplibre-gl.mjs";

const it = (navigator.language || "").toLowerCase().startsWith("it");
const t = (en, italian) => it ? italian : en;
document.documentElement.lang = it ? "it" : "en";
const panel = document.getElementById("panel");
const JOURNEYS = ["flight", "train", "bus", "ferry", "transfer", "car"];
const KINDS = { flight: t("Flight", "Volo"), train: t("Train", "Treno"), bus: t("Bus", "Autobus"), ferry: t("Ferry", "Traghetto"), transfer: t("Transfer", "Trasferimento"), car: t("Car", "Auto"), stay: t("Stay", "Alloggio"), activity: t("Activity", "Attività") };

/** An element with words or other elements in it. Never HTML: what is shared is only ever text. */
function el(name, className, ...inside) { const e = document.createElement(name); if (className) e.className = className; e.append(...inside.filter(x => x !== null && x !== undefined && x !== "")); return e }
/** Where the file lies. A server without https only while trying things on one's own computer. */
function address() {
  const h = decodeURIComponent(location.hash.slice(1));
  const own = ["127.0.0.1", "localhost"].includes(location.hostname) && h.startsWith("http://127.0.0.1:");
  const url = own ? h : "https://" + h;
  return /^https?:\/\/[a-z0-9.-]+(:\d+)?\/([\w.~-]+\/)*f\/[A-Za-z0-9]+\/[\w.-]+$/i.test(url) ? url : null;
}

// ── Time ───────────────────────────────────────────────────────────────────
const hasHour = m => typeof m?.local === "string" && m.local.includes("T");
/** The moment itself, out of the time on the clock there. */
function moment(m) {
  if (!hasHour(m)) return null;
  const wanted = Date.parse(m.local + "Z"); let at = wanted;
  try {
    const f = new Intl.DateTimeFormat("en-CA", { timeZone: m.zone, hourCycle: "h23", year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit" });
    for (let i = 0; i < 2; i++) { const p = Object.fromEntries(f.formatToParts(at).map(x => [x.type, x.value])); at += wanted - Date.parse(`${p.year}-${p.month}-${p.day}T${p.hour}:${p.minute}:${p.second}Z`) }
  } catch { return null }
  return at;
}
const clock = m => hasHour(m) ? m.local.slice(11, 16) : "";
const dayOf = m => m?.local?.slice(0, 10) ?? null;
const day = d => new Date(d + "T12:00:00Z").toLocaleDateString(it ? "it" : "en-GB", { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });
function span(ms) { const m = Math.max(0, Math.round(ms / 60000)), d = Math.floor(m / 1440), h = Math.floor(m / 60) % 24; return d ? `${d} ${d === 1 ? t("day", "giorno") : t("days", "giorni")}${h ? ` ${h} h` : ""}` : h ? `${h} h ${m % 60} min` : `${m} min` }

/** One end of a journey: as planned, and as it is now. */
function end(i, leaving) {
  const planned = leaving ? i.departs : i.arrives;
  const real = leaving ? i.departed ?? i.departs_expected : i.arrived ?? i.landed ?? i.arrives_expected;
  const now = hasHour(real) ? real : planned, late = hasHour(real) && hasHour(planned) ? Math.round((moment(real) - moment(planned)) / 60000) : null;
  return { planned, now, late, at: moment(now), done: !!(leaving ? i.departed ?? i.took_off : i.arrived ?? i.landed) };
}
const begins = i => JOURNEYS.includes(i.kind) ? i.departs ?? i.arrives : i.arrives ?? i.departs;

// ── What is shown ──────────────────────────────────────────────────────────
const placeName = p => p ? p.name + (p.code && p.code !== p.name ? ` (${p.code})` : "") : "";
const title = i => JOURNEYS.includes(i.kind) && (i.from || i.to) ? [placeName(i.from), placeName(i.to)].filter(Boolean).join(" → ") : i.name ?? KINDS[i.kind] ?? i.kind;
const carrier = i => [i.airline ?? i.company, i.number ?? i.service].filter(Boolean).join(" · ") + (i.operator && i.operator !== i.airline ? ` · ${t("operated by", "operato da")} ${i.operator}` : "");
function time(e) {
  if (!hasHour(e.now)) return el("span", "soft", "—");
  const moved = e.late && clock(e.planned) !== clock(e.now);
  return el("span", "", moved ? el("span", "was", clock(e.planned)) : null, el("span", "time " + (e.late === null ? "" : e.late >= 15 ? "bad" : e.late >= 5 ? "amber" : "good"), clock(e.now)));
}
function fact(name, value) { return value ? el("span", "", el("span", "soft", name + " "), el("b", "", String(value))) : null }
function journey(i, now) {
  const a = end(i, true), b = end(i, false), going = !i.cancelled && a.at && b.at && a.at <= now && now < b.at;
  const late = [a, b].map(e => e.late).findLast(l => l !== null);
  const said = i.cancelled ? el("span", "bad", t("Cancelled", "Cancellato")) : late === undefined ? null : late >= 5 ? el("span", late >= 15 ? "bad" : "amber", t(`${span(late * 60000)} late`, `${span(late * 60000)} di ritardo`)) : el("span", "good", t("On time", "In orario"));
  const side = (p, e, terminal, gate, name) => el("div", "", el("div", "soft", p?.code ?? "", p?.code ? " " : "", p?.name ?? ""), time(e), el("div", "facts", fact(t("Terminal", "Terminal"), terminal), fact(name, gate)));
  const platform = t("Platform", "Binario"), gate = "Gate";
  return el("div", "card" + (going ? " now" : ""),
    el("div", "row", el("span", "soft", KINDS[i.kind] ?? "", carrier(i) ? " · " + carrier(i) : ""), said ?? ""),
    el("div", "row", side(i.from, a, i.from_terminal, i.from_gate ?? i.from_platform, i.from_platform ? platform : gate), side(i.to, b, i.to_terminal, i.to_gate ?? i.to_platform, i.to_platform ? platform : gate)),
    i.belt ? el("div", "facts", fact(t("Baggage belt", "Nastro bagagli"), i.belt)) : null);
}
function other(i) {
  const [a, b] = [i.arrives, i.departs], hours = [clock(a), i.kind === "activity" ? clock(b) : ""].filter(Boolean).join(" – ");
  const until = i.kind === "stay" && dayOf(b) ? t("until ", "fino a ") + day(dayOf(b)) : "";
  return el("div", "card", el("div", "row", el("b", "", title(i)), hours), el("p", "soft", [KINDS[i.kind], i.place?.name !== i.name ? i.place?.name : "", until].filter(Boolean).join(" · ")), i.cancelled ? el("p", "bad", t("Cancelled", "Cancellato")) : null);
}
/** What comes next, and in how long. */
function next(trip, now) {
  const all = trip.items.filter(i => JOURNEYS.includes(i.kind) && !i.cancelled).map(i => ({ i, a: end(i, true), b: end(i, false) }));
  const going = all.find(x => x.a.at && x.b.at && x.a.at <= now && now < x.b.at), then = all.filter(x => x.a.at > now).sort((x, y) => x.a.at - y.a.at)[0];
  const x = going ?? then; if (!x) return null;
  return el("div", "card now", el("p", "soft", going ? t("Arrives in", "Arriva tra") : t("Leaves in", "Parte tra")), el("p", "big", span((going ? x.b.at : x.a.at) - now)), el("p", "", title(x.i)));
}
function draw(trip, stale) {
  const now = Date.now(), days = new Map();
  for (const i of trip.items) { const d = dayOf(begins(i)) ?? ""; days.set(d, [...(days.get(d) ?? []), i]) }
  const dates = [trip.start, trip.end].filter(Boolean).filter((d, n, all) => all.indexOf(d) === n).map(day).join(" – ");
  const age = now - Date.parse(trip.updated), fresh = age < 90000 ? t("just now", "adesso") : t(`${span(age)} ago`, `${span(age)} fa`);
  document.title = trip.name;
  panel.replaceChildren(el("h1", "", trip.name), el("p", "soft", dates), el("div", "", stale ? el("p", "bad", stale) : null), next(trip, now) ?? "",
    ...[...days].sort((a, b) => a[0] < b[0] ? -1 : 1).flatMap(([d, all]) => [el("h2", "", d ? day(d) : t("No date", "Senza data")), ...all.map(i => JOURNEYS.includes(i.kind) ? journey(i, now) : other(i))]),
    el("footer", "soft", t(`As of ${fresh}. This page is as fresh as the last time TripView ran for whoever shares it. Times are local to each place.`, `Aggiornato ${fresh}. Questa pagina è aggiornata all'ultima volta che TripView è stato aperto da chi la condivide. Gli orari sono quelli del luogo.`), " ", Object.assign(el("a", "", "TripView"), { href: "https://github.com/stignarnia/TripView", rel: "noreferrer" })));
}
function say(text) { panel.replaceChildren(el("h1", "", "TripView"), el("p", "", text)) }

// ── The map ────────────────────────────────────────────────────────────────
let map = null, shown = "";
/** The shortest way over the globe. */
function arc([x1, y1], [x2, y2]) {
  const r = Math.PI / 180, v = (x, y) => [Math.cos(y * r) * Math.cos(x * r), Math.cos(y * r) * Math.sin(x * r), Math.sin(y * r)], a = v(x1, y1), b = v(x2, y2), w = Math.acos(Math.min(1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]));
  if (w < 1e-6) return [[x1, y1], [x2, y2]];
  let last = x1; return Array.from({ length: 65 }, (_, n) => { const f = n / 64, p = Math.sin((1 - f) * w) / Math.sin(w), q = Math.sin(f * w) / Math.sin(w), [x, y, z] = [0, 1, 2].map(k => p * a[k] + q * b[k]); let lon = Math.atan2(y, x) / r; while (lon - last > 180) lon -= 360; while (last - lon > 180) lon += 360; last = lon; return [lon, Math.atan2(z, Math.hypot(x, y)) / r] });
}
function chart(trip) {
  const ways = trip.items.filter(i => i.from?.at && i.to?.at && !i.cancelled), spots = new Map();
  for (const p of trip.items.flatMap(i => [i.from, i.to, i.place])) if (p?.at) spots.set(p.at.join(), p);
  const all = JSON.stringify([ways.map(i => [i.from.at, i.to.at]), [...spots.keys()]]); if (all === shown) return; shown = all;
  if (!spots.size) { document.getElementById("map").hidden = true; return }
  const box = new maps.LngLatBounds(), lines = ways.map(i => i.kind === "flight" ? arc(i.from.at, i.to.at) : [i.from.at, i.to.at]);
  for (const p of [...lines.flat(), ...[...spots.values()].map(p => p.at)]) box.extend(p);
  map?.remove();
  maps.setWorkerUrl(new URL("map/maplibre-gl-worker.mjs", document.baseURI).href);
  map = new maps.Map({ container: "map", style: `https://tiles.openfreemap.org/styles/${matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "positron"}`, bounds: box, fitBoundsOptions: { padding: { top: 60, bottom: 60, left: 50, right: 100 }, maxZoom: 11 } });
  map.on("load", () => { map.addSource("ways", { type: "geojson", data: { type: "MultiLineString", coordinates: lines } }); map.addLayer({ id: "ways", type: "line", source: "ways", layout: { "line-cap": "round" }, paint: { "line-color": "#3b82f6", "line-width": 3 } }) });
  for (const p of spots.values()) new maps.Marker({ element: el("div", p.code ? "dot" : "dot small", el("span", "", p.code ?? p.name)) }).setLngLat(p.at).addTo(map);
}

// ── Asking ─────────────────────────────────────────────────────────────────
let trip = null;
async function ask() {
  const url = address();
  if (!url) return say(t("Here you see a trip that somebody shared with you, once you open the link they sent.", "Qui vedi un viaggio che qualcuno ha condiviso con te, quando apri il link che ti ha mandato."));
  let stale = "";
  try {
    const answer = await fetch(url, { cache: "no-store", credentials: "omit", referrerPolicy: "no-referrer" });
    const said = answer.ok ? await answer.json() : null;
    if (answer.status === 404 || said?.code === 404) { trip = null; map?.remove(); map = null; shown = ""; return say(t("This trip is not shared any more.", "Questo viaggio non è più condiviso.")) }
    if (said?.tripview_shared !== 1 || !Array.isArray(said.items)) throw new Error("not a trip");
    trip = said;
  } catch (e) {
    if (!trip) return say(t("The server of whoever shares this trip cannot be reached now. It is tried again every minute.", "Il server di chi condivide questo viaggio non è raggiungibile ora. Si riprova ogni minuto."));
    stale = t("The server cannot be reached now: this is how it was.", "Il server non è raggiungibile ora: questo è com'era.");
  }
  draw(trip, stale);
  try { chart(trip) } catch (e) { console.warn("the map:", e) }
}
ask();
setInterval(() => { if (!document.hidden) ask() }, 60000);
document.addEventListener("visibilitychange", () => { if (!document.hidden) ask() });
addEventListener("hashchange", () => { trip = null; ask() });
