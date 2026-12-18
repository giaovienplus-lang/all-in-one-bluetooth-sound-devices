export const hanhDongCua = (phim: [number, number][], cuChi: number) => phim.find((p) => p[0] === cuChi)?.[1] ?? null;
