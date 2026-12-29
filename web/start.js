// A file of its own, so the page can forbid every script written into its HTML.
const loading = document.getElementById("loading");
try {
  const { default: init } = await import("./crabyss.js");
  await init({ module_or_path: "crabyss_bg.wasm" });
  loading.remove();
} catch (error) {
  loading.textContent = "Crabyss could not load. Check your connection and reload the page. / โหลดไม่สำเร็จ เช็กอินเทอร์เน็ตแล้วโหลดหน้านี้ใหม่";
  throw error;
}
