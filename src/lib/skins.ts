/**
 * Skin presets — the layer above [`ThemePreset`](./themes.ts).
 *
 * **Themes** control the accent palette (emerald → indigo, sunset, …)
 * and the surface tint family. They don't touch shape, density,
 * typography or motion.
 *
 * **Skins** control the *language* of the UI: how dense it breathes,
 * what kind of materials its surfaces evoke, what typeface carries
 * the headings, how transitions feel. A skin can fundamentally
 * change the personality of the app the way a font swap or a
 * spacing-scale rewrite does in a real design system.
 *
 * The two axes are orthogonal so any (theme, skin) pair works.
 * A skin swap re-styles every surface that opts into the skin
 * tokens through Tailwind v4's `@theme inline` indirection (see
 * `app.css`) — no per-component branching required.
 *
 * Adding a new skin is a one-stop process: declare the tokens
 * here and the Settings → Appearance picker exposes it
 * automatically. Components that want to opt into a token simply
 * use the corresponding Tailwind utility (`rounded-card`,
 * `font-display`, `shadow-elevated`, etc.) instead of the
 * baseline equivalents.
 */

export type SkinId = "studio" | "fluid";

/**
 * The interface a skin paints. `classic` is the layout the app shipped
 * with until 1.x: the Home as a stack of sections, three right-edge
 * panels, a bordered sidebar and bar. `fluid` is the 2.0 interface —
 * the Home recomposed as a canvas, one tabbed right panel, the
 * sidebar as a rail of tiles, the top bar as a control rail, the
 * progress as the player bar's top edge. The views branch on this,
 * never on a skin id; the structure's stylesheet (`fluid.css`) is
 * keyed on the `data-layout` attribute, and a skin on that layout
 * paints its own material over it in its own file.
 */
export type SkinLayout = "classic" | "fluid";

export interface SkinPreset {
  /** Stable id used as the persisted value and the `data-skin` attribute. */
  id: SkinId;
  /** Which interface the skin paints; see {@link SkinLayout}. */
  layout: SkinLayout;
  /**
   * How the fluid layout draws its signature pieces; read only when
   * `layout` is `fluid`. Fluid's wave runs along the player bar's top
   * edge and its Mood Radio is one tempo band.
   */
  fluid?: {
    /**
     * `edge`: the wave along the player bar's top edge. `inline`: the
     * classic row in the bar's centre column, painted by the skin.
     * `horizon`: a straight line along the top edge whose played part
     * spills its light down into the bar (`ProgressBar`'s `horizon`
     * variant).
     */
    progress: "edge" | "inline" | "horizon";
    /**
     * `spectrum`: one tempo band. `capsules`: five glass sheets (their
     * structure lives in `liquid.css`). `tuner`: a tuning dial, the
     * moods as stations and a needle on the chosen one, with a readout
     * beside it (`MoodTuner`, structure in `fluid.css`).
     */
    moodRadio: "spectrum" | "capsules" | "tuner";
  };
  /** i18n key suffix, e.g. `appearance.skins.fluid.label`. */
  labelKey: string;
  /**
   * One-sentence i18n description shown under the radio in the
   * picker — gives the user a feel for the mood before they
   * commit.
   */
  descriptionKey: string;
  /**
   * Density tokens — spacing-scale multipliers used by the
   * Sidebar / TopBar / PlayerBar / list rows. Values are
   * unitless and multiply Tailwind's default 0.25-rem scale
   * inside the `@theme inline` block.
   *
   * Convention: `1.0` = current Studio density. Fluid sits
   * around `1.35-1.5` for a magazine-style airier feel.
   */
  density: {
    /** Sidebar nav row vertical padding. */
    navRow: number;
    /** TopBar height. */
    topBar: number;
    /** TrackTable row height. */
    listRow: number;
    /** Generic card / section padding. */
    cardPad: number;
  };
  /**
   * Radius tokens (in CSS `px` or `rem` strings). Skin chooses
   * whether the UI reads as Apple-style pillows (1rem), magazine
   * paper (0.125rem), or pill-shaped neon chips (9999px).
   */
  radius: {
    card: string;
    button: string;
    input: string;
    pill: string;
  };
  /**
   * Surface material tokens. Each skin can set its own material
   * (no shadows, no blur, optional grain). Studio is the
   * Apple-Music-ish soft-shadow baseline. Future Pulse / Lounge
   * skins will pile on the heavier-handed materials (neon
   * glows, glass blurs).
   */
  surface: {
    /** Card-level shadow CSS value (e.g. `none`, `0 1px 2px …`). */
    shadowCard: string;
    /** Elevated panel shadow (PlayerBar, modals). */
    shadowElevated: string;
    /** Backdrop-filter value for glass panels (`none` for non-blur). */
    backdrop: string;
    /** Hairline divider color override — a skin can choose a
     *  warm sepia ink line, Studio keeps the zinc-200 default. */
    divider: string;
    /**
     * Subtle texture overlay (e.g. paper grain). Empty string
     * disables. Studio leaves it blank for flat surfaces.
     */
    grain: string;
  };
  /**
   * Typography tokens. The hero swap most users will feel.
   * A skin can swap the display family so
   * sidebar / topbar headings carry a magazine feel; Studio
   * sticks with the system sans baseline.
   */
  typography: {
    /** Heading font-weight (Studio uses semibold). */
    headingWeight: number;
    /** Display letter-spacing — tighter or looser spacing. */
    displayTracking: string;
  };
  /**
   * Motion tokens — translation of the skin's mood into Framer
   * Motion-friendly numbers. Read by `MotionConfig` at the
   * application root so every animated subtree picks up the
   * skin's pace without component-level conditionals.
   */
  motion: {
    /** Generic transition duration in seconds. */
    duration: number;
    /** Spring stiffness for the "snap" presets. */
    springStiffness: number;
    /** Spring damping for the "snap" presets. */
    springDamping: number;
    /** CSS `easing-function` token for non-spring transitions. */
    ease: string;
  };
}

/** The skin a profile gets until it picks one: Fluid, since 2.0. */
export const DEFAULT_SKIN_ID: SkinId = "fluid";
/** The skin safe mode and the crash marker fall back to: Studio, the
 *  one whose stylesheet (`studio.css`) draws only flat boxes — no blur,
 *  filter, gradient or loop — so a skin that makes the webview unusable
 *  can never be the one the recovery lands on. */
export const RECOVERY_SKIN_ID: SkinId = "studio";

export const SKIN_PRESETS: SkinPreset[] = [
  {
    id: "fluid",
    layout: "fluid",
    fluid: { progress: "edge", moodRadio: "spectrum" },
    labelKey: "settings.appearance.skins.fluid.label",
    descriptionKey: "settings.appearance.skins.fluid.description",
    density: {
      // More room around the music, ordinary density
      // where the user navigates: lists stay close to Studio.
      navRow: 1.05,
      topBar: 1.0,
      listRow: 1.05,
      cardPad: 1.2,
    },
    radius: {
      // One scale: soft corners on surfaces, full pills on actions.
      card: "0.875rem",
      button: "9999px",
      input: "0.625rem",
      pill: "9999px",
    },
    surface: {
      shadowCard: "none",
      shadowElevated: "0 8px 20px -10px rgb(0 0 0 / 0.6)",
      backdrop: "none",
      divider: "rgb(255 255 255 / 0.07)",
      grain: "",
    },
    typography: {
      headingWeight: 560,
      displayTracking: "-0.03em",
    },
    motion: {
      // Settled, not springy: one ease-out for everything, a touch
      // longer than Studio so a hover lift reads as weight.
      duration: 0.32,
      springStiffness: 200,
      springDamping: 28,
      ease: "cubic-bezier(0.22, 1, 0.36, 1)",
    },
  },
  {
    id: "studio",
    // The classic layout, refined: a neutral canvas, flat surfaces and
    // 1 px lines, the covers as the only colour. `studio.css` draws the
    // chrome with nothing a renderer without a GPU pays for; the
    // direction is written in `docs/design/studio-refined.md`.
    layout: "classic",
    labelKey: "settings.appearance.skins.studio.label",
    descriptionKey: "settings.appearance.skins.studio.description",
    density: {
      navRow: 1.0,
      topBar: 1.0,
      listRow: 1.0,
      cardPad: 1.0,
    },
    radius: {
      card: "0.75rem",
      button: "0.75rem",
      input: "0.5rem",
      pill: "9999px",
    },
    surface: {
      shadowCard: "0 1px 2px 0 rgb(0 0 0 / 0.05)",
      shadowElevated: "0 4px 12px -2px rgb(0 0 0 / 0.08)",
      backdrop: "none",
      // `currentColor` resolution: leaves the existing zinc-200 /
      // zinc-700 dark hairlines as-is — components using
      // `border-zinc-200 dark:border-zinc-700` keep working.
      // Components that opt into `border-divider` get this value.
      divider: "rgb(228 228 231)", // zinc-200
      grain: "",
    },
    typography: {
      headingWeight: 600,
      displayTracking: "-0.011em",
    },
    motion: {
      duration: 0.25,
      springStiffness: 320,
      springDamping: 28,
      ease: "cubic-bezier(0.16, 1, 0.3, 1)",
    },
  },

];

export function findSkin(id: string | null | undefined): SkinPreset {
  if (!id) return SKIN_PRESETS.find((s) => s.id === DEFAULT_SKIN_ID)!;
  return (
    SKIN_PRESETS.find((s) => s.id === id) ??
    SKIN_PRESETS.find((s) => s.id === DEFAULT_SKIN_ID)!
  );
}

/**
 * Apply the skin's CSS variables + `data-skin` attribute to the
 * document root. Mirrors [`applyTheme`](./themes.ts) — every
 * token is set on every call so swapping back to Studio clears
 * the previous skin's overrides cleanly.
 */
export function applySkin(skin: SkinPreset) {
  const root = document.documentElement;

  // Density — these go directly into Tailwind v4 `@theme inline`
  // bindings in app.css, so writing them retints every utility
  // that opts in (`p-nav`, `h-topbar`, …) without component
  // edits.
  root.style.setProperty("--skin-density-nav", `${skin.density.navRow}`);
  root.style.setProperty("--skin-density-topbar", `${skin.density.topBar}`);
  root.style.setProperty("--skin-density-list", `${skin.density.listRow}`);
  root.style.setProperty("--skin-density-card", `${skin.density.cardPad}`);

  // Radius
  root.style.setProperty("--skin-radius-card", skin.radius.card);
  root.style.setProperty("--skin-radius-button", skin.radius.button);
  root.style.setProperty("--skin-radius-input", skin.radius.input);
  root.style.setProperty("--skin-radius-pill", skin.radius.pill);

  // Surface
  root.style.setProperty("--skin-shadow-card", skin.surface.shadowCard);
  root.style.setProperty("--skin-shadow-elevated", skin.surface.shadowElevated);
  root.style.setProperty("--skin-backdrop", skin.surface.backdrop);
  root.style.setProperty("--skin-divider", skin.surface.divider);
  root.style.setProperty("--skin-grain", skin.surface.grain || "none");

  // Typography
  root.style.setProperty(
    "--skin-heading-weight",
    `${skin.typography.headingWeight}`,
  );
  root.style.setProperty(
    "--skin-display-tracking",
    skin.typography.displayTracking,
  );

  // Motion — read by MotionConfig at the application root.
  root.style.setProperty("--skin-motion-duration", `${skin.motion.duration}s`);
  root.style.setProperty(
    "--skin-motion-spring-stiffness",
    `${skin.motion.springStiffness}`,
  );
  root.style.setProperty(
    "--skin-motion-spring-damping",
    `${skin.motion.springDamping}`,
  );
  root.style.setProperty("--skin-motion-ease", skin.motion.ease);

  root.setAttribute("data-skin", skin.id);
  root.setAttribute("data-layout", skin.layout);
}
