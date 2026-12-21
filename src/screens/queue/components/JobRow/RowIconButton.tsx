import type { ReactNode } from "react";

interface Props {
  label: string;
  className?: string;
  onClick: () => void;
  children: ReactNode;
}

export function RowIconButton({ label, className, onClick, children }: Props) {
  const cls = className ? `btn btn-quiet btn-icon btn-sm ${className}` : "btn btn-quiet btn-icon btn-sm";
  return (
    <button type="button" className={cls} aria-label={label} title={label} onClick={onClick}>
      {children}
    </button>
  );
}
