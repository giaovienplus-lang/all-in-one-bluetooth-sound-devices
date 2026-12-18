import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource/be-vietnam-pro/400.css";
import "@fontsource/be-vietnam-pro/600.css";
import "@fontsource/be-vietnam-pro/700.css";
import "./dung-chung/giao-dien.css";
import App from "./App";
import { apDungGiaoDien } from "./modules/cai-dat-app";
import { ThongBaoKetNoi } from "./modules/thong-bao-ket-noi";

// đặt sáng/tối trước khi vẽ để không nháy màu
apDungGiaoDien();

// cửa sổ popup "vừa kết nối" dùng chung bản dựng, phân biệt bằng #thong-bao/<địa chỉ>
const laThongBao = location.hash.startsWith("#thong-bao");
if (laThongBao) document.documentElement.classList.add("cua-so-thong-bao");

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>{laThongBao ? <ThongBaoKetNoi /> : <App />}</React.StrictMode>,
);
