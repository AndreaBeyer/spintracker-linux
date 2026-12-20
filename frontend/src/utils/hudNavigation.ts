/** The live HUD cannot attach to poker tables on Linux yet. */
export function canShowHudTab(platform = navigator.platform): boolean {
  return !/^Linux\b/i.test(platform)
}
