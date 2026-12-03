// Onboarding lives inside the Hub Menu (📖 How to Play tab, `H` hotkey).
// The historical auto-popping #intro-card was retired: a random popup on
// spawn blocked the first gameplay input and duplicated the guide tab.
// The IntroOverlay class stays exported as a no-op so main.js imports and
// the `intro?.show()` call on welcome keep working unchanged.

export class IntroOverlay {
  constructor() { this._dismissed = true; }
  /** No-op: onboarding is now the guide tab in the Hub Menu. */
  show() {}
  /** No-op retained for API compatibility. */
  _dismiss() {}
}
