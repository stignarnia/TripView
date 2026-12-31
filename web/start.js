// TripView itself, compiled for the browser: see app/src/web.rs.
import init from "./tripview.js";

// The graphics card can be lost, by a fault of its driver or on a phone in the background. The page would stay black, so it starts again.
let again = false;
function lost(webgpu) {
  if (again) return;
  again = true;
  try {
    webgpu &&= localStorage.getItem("webgpu broke in") !== navigator.userAgent;
    // After a fault of WebGPU this browser gets WebGL2, until it is another version.
    if (webgpu) localStorage.setItem("webgpu broke in", navigator.userAgent);
    // Twice within 10 seconds: starting again does not help.
    const last = +sessionStorage.getItem("again");
    if (!webgpu && Date.now() - last < 10_000) return;
    sessionStorage.setItem("again", Date.now());
  } catch { return; }
  if (!document.hidden) location.reload();
  else document.addEventListener("visibilitychange", () => location.reload(), { once: true });
}
addEventListener("graphicslost", () => lost(true));
addEventListener("webglcontextlost", e => { if (e.target.isConnected) lost(false); }, true);

// In a computer with two graphics cards the page has to be drawn by the one that draws the browser's window. From the other one nothing arrives: the page is black, with no error, and with some drivers all breaks down.
// So WebGPU is asked for the card that WebGL2 is on, which is the browser's own, and is taken only if a picture really comes out of it. Else it is WebGL2.
async function arrives(adapter) {
  const device = await adapter.requestDevice();
  try {
    const from = document.createElement("canvas"), to = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    from.width = from.height = 64;
    const context = from.getContext("webgpu");
    context.configure({ device, format: navigator.gpu.getPreferredCanvasFormat() });
    for (let i = 0; i < 3; i++) {
      const work = device.createCommandEncoder();
      work.beginRenderPass({ colorAttachments: [{ view: context.getCurrentTexture().createView(), loadOp: "clear", storeOp: "store", clearValue: [1, 0.5, 0, 1] }] }).end();
      device.queue.submit([work.finish()]);
      to.drawImage(from, 0, 0, 4, 4);
      const [r, g, b] = to.getImageData(1, 1, 1, 1).data;
      if (r > 240 && g > 100 && g < 150 && b < 15) return true;
      await new Promise(r => setTimeout(r, 20));
    }
    return false;
  } finally { device.destroy(); }
}
const makers = [["nvidia", /nvidia|geforce|quadro/i], ["amd", /amd|radeon/i], ["intel", /intel/i], ["apple", /apple/i], ["qualcomm", /adreno|qualcomm/i], ["arm", /mali|\barm\b/i]];
async function graphics() {
  try {
    if (!navigator.gpu || localStorage.getItem("webgpu broke in") === navigator.userAgent) return "webgl";
    const gl = document.createElement("canvas").getContext("webgl2");
    const names = gl ? [gl.getParameter(gl.RENDERER), gl.getExtension("WEBGL_debug_renderer_info") && gl.getParameter(0x9246)].join(" ") : "";
    gl?.getExtension("WEBGL_lose_context")?.loseContext();
    const own = makers.find(m => m[1].test(names))?.[0];
    for (const power of own === "nvidia" ? ["high-performance", "low-power"] : ["low-power", "high-performance"]) {
      const adapter = await navigator.gpu.requestAdapter({ powerPreference: power });
      // Where the browser says whose card it is, another one is not even tried.
      const maker = adapter && makers.find(m => m[1].test(adapter.info?.vendor ?? ""))?.[0];
      if (adapter && !(own && maker && own !== maker) && await arrives(adapter)) return power;
    }
  } catch (e) { console.warn("WebGPU:", e); }
  return "webgl";
}

// The program comes while the card is looked for.
const program = fetch(new URL("tripview_bg.wasm", import.meta.url));
document.documentElement.dataset.graphics = await Promise.race([graphics(), new Promise(r => setTimeout(r, 4000, "webgl"))]);
await init({ module_or_path: program });
