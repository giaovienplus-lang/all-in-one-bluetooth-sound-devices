interface Props {
  bat: boolean | null;
  cho?: boolean;
  tat?: boolean;
  nhan: string;
  khiDoi: (bat: boolean) => void;
}

export function CongTac({ bat, cho, tat, nhan, khiDoi }: Props) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={bat === true}
      aria-label={nhan}
      className={`cong-tac${bat ? " bat" : ""}${cho ? " cho" : ""}`}
      disabled={tat || cho || bat === null}
      onClick={() => khiDoi(!bat)}
    >
      <span className="cong-tac-nut" />
    </button>
  );
}
