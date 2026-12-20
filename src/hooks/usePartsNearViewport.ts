import { type RefObject, useEffect, useState } from "react";

interface WindowedRows {
  includes: (index: number) => boolean;
  height: (index: number) => number;
}

export function usePartsNearViewport(
  scroller: RefObject<HTMLElement | null>,
  rows: RefObject<Array<HTMLElement | null>>,
  enabled: boolean,
  documentKey: unknown,
  estimatedHeight: number,
): WindowedRows {
  const [windowed, setWindowed] = useState<{
    key: unknown;
    visible: Set<number>;
  } | null>(null);
  const [sizes, setSizes] = useState<{
    key: unknown;
    heights: Map<number, number>;
  } | null>(null);

  useEffect(() => {
    const root = scroller.current;
    if (!enabled || root === null) return;
    const observer = new IntersectionObserver(
      (entries) => {
        setWindowed((previous) => {
          const before =
            previous?.key === documentKey ? previous?.visible : null;
          const visible = new Set(before);
          for (const entry of entries) {
            const index = Number(
              (entry.target as HTMLElement).dataset.lyricsRow,
            );
            if (entry.isIntersecting) visible.add(index);
            else visible.delete(index);
          }
          if (
            before &&
            visible.size === before.size &&
            [...visible].every((i) => before.has(i))
          ) {
            return previous;
          }
          return { key: documentKey, visible };
        });
      },
      { root, rootMargin: "600px 0px" },
    );
    const resize = new ResizeObserver((entries) => {
      const measured = entries.flatMap(({ target }) => {
        const row = target as HTMLElement;
        return row.hasChildNodes()
          ? [[Number(row.dataset.lyricsRow), row.offsetHeight] as const]
          : [];
      });
      if (!measured.length) return;
      setSizes((previous) => {
        const before = previous?.key === documentKey ? previous?.heights : null;
        if (
          before &&
          measured.every(([index, size]) => before.get(index) === size)
        ) {
          return previous;
        }
        const heights = new Map(before);
        for (const [index, size] of measured) heights.set(index, size);
        return { key: documentKey, heights };
      });
    });
    for (const row of rows.current) {
      if (!row || !root.contains(row) || row.dataset.lyricsRow === undefined)
        continue;
      observer.observe(row);
      resize.observe(row);
    }
    return () => {
      observer.disconnect();
      resize.disconnect();
    };
  }, [scroller, rows, enabled, documentKey]);

  return {
    includes: (index) =>
      !enabled ||
      (windowed?.key === documentKey && windowed !== null
        ? windowed.visible.has(index)
        : index < 12),
    height: (index) =>
      (sizes?.key === documentKey ? sizes?.heights.get(index) : undefined) ??
      estimatedHeight,
  };
}
