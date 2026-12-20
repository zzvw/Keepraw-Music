import icon from "../../../keepraw/brand/icon.svg";

export function KeeprawLogo({ className }: { className?: string }) {
  return <img src={icon} alt="" decoding="async" className={className} />;
}
