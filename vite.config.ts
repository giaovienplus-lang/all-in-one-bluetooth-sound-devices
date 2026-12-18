import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Cổng 1450: 1420 là Trợ Lý Giáo Viên Plus, 1430 là Xếp TKB, 1440 là Quét Ổ.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1450, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
});
