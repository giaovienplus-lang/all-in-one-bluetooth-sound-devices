/** Esc chỉ nên đóng hộp nằm trên cùng khi có hộp chồng lên nhau. */
export function laTrenCung(el: HTMLElement | null) {
  const ds = document.querySelectorAll('[aria-modal="true"]');
  return !el || ds[ds.length - 1] === el;
}
