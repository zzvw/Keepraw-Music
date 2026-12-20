interface WaveFlowLogoProps {
  className?: string;
  style?: React.CSSProperties;
  /** Swell while true (the rail passes "music is playing"); settle when false. */
}

// The small-size drawing's centre line in a 256 box: one and a half
// periods of a sine between y = MID ± AMP, its ends on the inflection
// points so it reads W and not M. Stroked at 46 with round caps it is
// the kit's outlined symbol, which is why the mark is drawn as a
// stroke.
const MID = 124;
const AMP = 60;
// Where the Bézier handles sit, as a share of the amplitude.
const HANDLE = 31.1 / 60;

/** The W with its two troughs and its crest at their own amplitudes. */
function wavePath(trough1: number, crest: number, trough2: number): string {
  const at = (a: number, sign: number) => MID + sign * a;
  const handle = (a: number, sign: number) => MID + sign * a * HANDLE;
  return (
    `M35 ${MID}` +
    ` C45.23 ${handle(trough1, 1)} 54.84 ${at(trough1, 1)} 66 ${at(trough1, 1)}` +
    ` C77.16 ${at(trough1, 1)} 86.77 ${handle(trough1, 1)} 97 ${MID}` +
    ` C107.23 ${handle(crest, -1)} 116.84 ${at(crest, -1)} 128 ${at(crest, -1)}` +
    ` C139.16 ${at(crest, -1)} 148.77 ${handle(crest, -1)} 159 ${MID}` +
    ` C169.23 ${handle(trough2, 1)} 178.84 ${at(trough2, 1)} 190 ${at(trough2, 1)}` +
    ` C201.16 ${at(trough2, 1)} 210.77 ${handle(trough2, 1)} 221 ${MID}`
  );
}

const REST = wavePath(AMP, AMP, AMP);

/**
 * The WaveFlow symbol: the W of the name drawn as one and a half periods
 * of a sine, a single monoline stroke, the small-size drawing (stroke
 * 46 / 256) that keeps its troughs open at 16-24 px. It paints in
 * `currentColor` and nothing else, no gradient: the caller or the skin
 * picks the colour (the fluid rail puts it in the accent).
 * Decorative: every caller sets the name next to it.
 */
export function WaveFlowLogo({
  className = "w-8 h-8",
  style,
}: WaveFlowLogoProps) {
  return (
    <svg
      viewBox="0 0 256 256"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      style={style}
      aria-hidden="true"
      focusable="false"
    >
      <path
        d={REST}
        fill="none"
        stroke="currentColor"
        strokeWidth={46}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
