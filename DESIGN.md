---
name: "Hoardling"
description: "An engraved banknote and daily ledger for Android."
colors:
  lagoon: "#202D97"
  lagoon-dark: "#151E6C"
  action: "#293AC5"
  action-dark: "#B7C3FF"
  on-action: "#FFFFFF"
  on-action-dark: "#13206D"
  gold: "#FFBE89"
  ink: "#141844"
  thread: "#91ABFF"
  butter: "#F8F9FF"
  mist: "#D0D9FF"
  mist-dark: "#C3CDFF"
  sheet: "#F6F7FF"
  sheet-dark: "#11142D"
  on-sheet: "#14183E"
  on-sheet-dark: "#F0F2FF"
  quiet: "#51597B"
  quiet-dark: "#AEB7DF"
  credit: "#006B54"
  credit-dark: "#79E6C1"
typography:
  displayLarge:
    fontFamily: "Bricolage Grotesque"
    fontSize: "56px"
    fontWeight: 680
    lineHeight: 1
    letterSpacing: "-1.5px"
  headlineSmall:
    fontFamily: "Bricolage Grotesque"
    fontSize: "30px"
    fontWeight: 690
    lineHeight: 1.15
    letterSpacing: "-0.8px"
  appBar:
    fontFamily: "Bricolage Grotesque"
    fontSize: "24px"
    fontWeight: 710
    lineHeight: 1.15
    letterSpacing: "0px"
  titleLarge:
    fontFamily: "Bricolage Grotesque"
    fontSize: "20px"
    fontWeight: 650
    lineHeight: 1.25
    letterSpacing: "0px"
  titleMedium:
    fontFamily: "Bricolage Grotesque"
    fontSize: "16px"
    fontWeight: 625
    lineHeight: 1.3
    letterSpacing: "0px"
    fontFeature: "\"tnum\""
  bodyLarge:
    fontFamily: "Bricolage Grotesque"
    fontSize: "16px"
    fontWeight: 475
    lineHeight: 1.35
    letterSpacing: "0px"
  bodyMedium:
    fontFamily: "Bricolage Grotesque"
    fontSize: "14px"
    fontWeight: 460
    lineHeight: 1.4
    letterSpacing: "0px"
  labelLarge:
    fontFamily: "Bricolage Grotesque"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0px"
  filledButton:
    fontFamily: "Bricolage Grotesque"
    fontSize: "17px"
    fontWeight: 660
    lineHeight: 1.2
    letterSpacing: "0px"
rounded:
  outline: "14px"
  control: "16px"
  bank: "20px"
  ledger: "28px"
spacing:
  compact: "8px"
  row: "12px"
  gap: "16px"
  field: "18px"
  note: "22px"
  ledger: "24px"
components:
  button-filled:
    backgroundColor: "{colors.action}"
    textColor: "{colors.on-action}"
    typography: "{typography.filledButton}"
    rounded: "{rounded.control}"
  button-note:
    backgroundColor: "{colors.gold}"
    textColor: "{colors.ink}"
    typography: "{typography.filledButton}"
    rounded: "{rounded.control}"
  button-outlined:
    textColor: "{colors.action}"
    typography: "{typography.labelLarge}"
    rounded: "{rounded.outline}"
  button-text:
    textColor: "{colors.action}"
    typography: "{typography.labelLarge}"
  field:
    textColor: "{colors.on-sheet}"
    typography: "{typography.bodyLarge}"
    rounded: "{rounded.control}"
    padding: "{spacing.field}"
  bank-card:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.on-sheet}"
    typography: "{typography.titleLarge}"
    rounded: "{rounded.bank}"
    padding: "16px 20px"
  service:
    textColor: "{colors.butter}"
    typography: "{typography.bodyMedium}"
    rounded: "{rounded.outline}"
  ledger-row:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.on-sheet}"
    typography: "{typography.bodyLarge}"
    padding: "12px 24px"
---

# Design System: Hoardling

## Overview

**Creative North Star: "The engraved banknote"**

A dragon guards the center of a two-color guilloche seal. Once a balance is available, the dragon gives way to the figures. Part of the engraving remains visible at the right edge, fading as it approaches the text.

The account reads like a single note resting on a ledger. The blue field holds the account name, balance and read time together. The paper below gives each payment a line, with room for a long bank label and a fixed right edge for the amount.

**Key Characteristics:**

- Ultramarine ground with apricot details
- A full seal at entry and a cropped rosette behind the balance
- Large white figures and a right-aligned column of signed amounts
- A continuous ledger with day headings

## Colors

The two themes share the seal and the light lettering on the note. The paper and its writing reverse in dark mode. Paired values below follow light and dark order.

### Primary

- **Ultramarine** (#202D97 / #151E6C) fills the account header, lock screen and bank picker.
- **Action blue** (#293AC5 / #B7C3FF) marks filled actions, focused fields and service icons on paper. Use white or midnight blue (#FFFFFF / #13206D) for text on the filled action.

### Secondary

- **Apricot** (#FFBE89) picks out the seal, the principal action on blue and account problems. **Seal ink** (#141844) forms the seal center and lettering on apricot.
- **Blue thread** (#91ABFF) draws the outer loops and fine rings of the engraving.

### Tertiary

- **Credit green** (#006B54 / #79E6C1) marks incoming amounts and their arrows.

### Neutral

- **Ivory** (#F8F9FF) carries figures and controls on ultramarine. **Mist** (#D0D9FF / #C3CDFF) carries the time and supporting lines.
- **Paper** (#F6F7FF / #11142D) holds **ledger ink** (#14183E / #F0F2FF) for names and debits. **Slate** (#51597B / #AEB7DF) distinguishes dates and secondary text.

**Transaction signs.** Keep the sign on every transaction amount. A credit must still read as incoming when the color and arrow are absent.

## Typography

Bricolage Grotesque supplies the display, body and labels. Flutter sets the variable weight and matches optical size to the base size, clamped to 12 through 96. The theme sets no custom fallback. Dimensions in the tokens use px for Flutter logical pixels before text scaling.

### Hierarchy

- **Display** uses close spacing for the balance (56, weight 680, line height 1, tracking −1.5). Scale the complete figure down to fit.
- **Headlines** use 30 at 690 with 1.15 line height and −0.8 tracking. The lock title increases to 36 with −1.3 tracking.
- **Titles** step from 24 for service pages to 20 for bank names. Day headings and amounts use 16 at 625 with tabular figures.
- **Body** sets payment descriptions at 16 and status lines at 14. The service menu uses a compact 13 with a centered label.
- **Actions** use 17 at 660 for filled buttons and 16 at 600 for text buttons.

## Layout

Keep the bank name and Lock control above the scrollable account. Inset the note by 22 and the ledger rows by 24. Within a row, divide the remaining space equally between label and amount, separated by 16. Hide the 36-wide direction circle and its 12 gap when the scaled 16 reaches more than 21.

The service menu uses 8 on each side and 10 between runs. Divide the available width by the scaled size of 91. Fit four, two or one equal columns, choosing two when three would fit. The lock content caps at 390 inside 28 of padding. The bank picker caps at 620 including 24 of padding.

## Elevation & Depth

The paper meets the note along a clean edge. Bank cards and app bars have zero elevation, including after scrolling. Blend the theme action color over paper at 6.5% for fields and direction circles, and at 11% for the bank icon surround. Modal sheets use Material's scrim and drag handle. There are no custom drop shadows.

## Shapes

Round only the upper corners of the activity sheet (28). Bank cards use 20 on every corner, fields and filled actions use 16, and outlined actions and service tap areas use 14. Keep the seal and icon surrounds circular. The rosette uses two bands of 18 paths at a stroke width of 0.7.

## Components

### Dragon seal

The dragon sits within a ring of fine engraved lines. Use the existing `assets/dragon.webp` at 54% of the seal width inside the painted rings. The seal spans 232 on the lock screen, 205 at bank selection and 148 before a reading. The account header crops a 200-wide engraving by 52 at the right. Keep the artwork decorative and outside the accessibility tree.

### Buttons

A filled action takes the strongest contrast on its surface. On the note, use apricot for biometric access (minimum 302 × 56) and refresh or sign-in (minimum 100 × 48). On paper, use action blue for form submission (minimum 56 × 54). Text actions and outlined retries have a minimum target of 48 × 48. Let Material handle press and focus feedback. During refresh, disable the action and pair the spinner with “Refreshing”.

### Sign-in fields

A tinted fill groups each label with its leading icon. Use 18 of internal padding and 16 below each field. Focus adds a 2-wide action-colored stroke. Mask both customer ID and password. Disable code submission until all six digits are present.

### Bank card

One card represents one provider. Give its row 20 of horizontal and 16 of vertical padding. Pair the name with a saved time when available, a circular bank icon and a trailing chevron. Make the whole row tappable.

### Service navigation

A 24-wide symbol sits inside a 48-wide circle of ivory at 13% opacity. Leave 6 before the label. Disable these targets while the account is busy. More opens a list of named services. Service pages announce errors in the theme error color and offer an outlined retry.

### Ledger row

Each row opens a detail sheet. Allow the provider label to wrap and fit the signed amount against the right edge. Use 12 above and below the row, with the day heading above its first entry. Keep the read time or saved-copy status visible under the balance.

## Do's and Don'ts

### Do:

- **Do** retain the bank’s original labels within the English interface.
- **Do** let service actions wrap as text grows and keep touch targets at least 48 wide and tall.
- **Do** pair refresh motion with a text status and respect reduced motion.

### Don't:

- **Don't** place individual payments in separate cards.
- **Don't** extend the full dragon seal behind the balance.
- **Don't** rely on green alone to distinguish a credit.
