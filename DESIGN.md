# Design System: Puddle（浮鸭） — Liquid Glass Edition

## 1. Visual Theme & Atmosphere
An optical, macOS-native **Liquid Glass** utility interface engineered for instant keyboard-first recall. The atmosphere balances tactile physicality with cockpit precision: translucent smoked-quartz surfaces refract the user's underlying desktop wallpaper through a soft 28px–36px Gaussian blur, framed by razor-thin directional specular rims that catch ambient light along the top and leading edges.

- **Density:** Daily App Balanced (6/10) — compact enough to scan 8–10 clipboard entries at a glance without visual crowding.
- **Variance:** Offset Asymmetric (6/10) — breaks the generic single-column list into a deliberate 58% / 42% asymmetric split (stream on the left, contextual optical preview inspector on the right).
- **Motion:** Fluid Tactile (6/10) — crisp spring-calibrated highlight capsules, staggered list reveals, and subtle refraction sheen on hover; zero sluggish bounce or decorative distractions.

---

## 2. Color Palette & Roles

All neutrals sit on a single cool **Obsidian / Slate** temperature axis. Pure black (`#000000`), purple/cyan AI neon glows, and oversaturated gradients are strictly forbidden. Maximum **one** accent color, calibrated below 50% saturation.

### Dark Glass Mode (Primary — macOS Dark / VibrantDark)
- **Smoked Glass Shell** (`rgba(22, 25, 31, 0.62)` / solid fallback `#16191F`) — Primary floating panel container over `NSVisualEffectView` (`HUDWindow` / `Popover` vibrancy).
- **Frosted Well** (`rgba(15, 17, 22, 0.42)` / `#0F1116`) — Recessed search bar well, inspector preview stage, and keyboard shortcut keycaps.
- **Liquid Capsule Surface** (`rgba(255, 255, 255, 0.08)`) — Hovered row fill, secondary pill buttons, and segmented filter container.
- **Selected Glass Pill** (`rgba(76, 130, 184, 0.22)`) — Active/selected clipboard item highlight paired with a 1px Glacier Cobalt specular border.
- **Specular Rim Top** (`rgba(255, 255, 255, 0.24)`) — 1px top inner highlight (`inset 0 1px 0`) simulating curved glass refraction.
- **Hairline Glass Edge** (`rgba(255, 255, 255, 0.10)`) — Outer panel rim, split-pane vertical divider, and subtle row separators.
- **Porcelain Ink** (`#F1F3F6`) — Primary entry text, headings, and active filter labels.
- **Mist Slate** (`#9AA3B2`) — Secondary metadata (source app, relative timestamps, file paths, placeholders).
- **Ash Slate** (`#677080`) — Tertiary footer hints, inactive icon strokes, and keycap legends.
- **Glacier Cobalt** (`#4C82B8`, HSL `210°, 43%, 51%`) — **Single Primary Accent** for active selection borders, focus rings, toggle ON track, pinned indicator, and primary action buttons.
- **Muted Crimson** (`#C25E66`, HSL `355°, 45%, 56%`) — Destructive semantic state only (delete hover, clear history confirmation).

### Light Glass Mode (Adaptive — macOS Light / VibrantLight)
- **Frosted Pearl Shell** (`rgba(246, 248, 251, 0.68)` / `#F6F8FB`) — Primary floating panel container.
- **Porcelain Well** (`rgba(226, 232, 240, 0.45)` / `#E2E8F0`) — Recessed search bar and preview stage.
- **Ink Charcoal** (`#181B22`) — Primary text (never `#000000`).
- **Muted Slate** (`#5A6475`) — Secondary metadata and labels.
- **Specular Rim Top (Light)** (`rgba(255, 255, 255, 0.78)`) — Crisp luminous edge along top glass bevel.
- **Hairline Edge (Light)** (`rgba(24, 27, 34, 0.10)`) — Structural dividers.
- **Glacier Cobalt (Light)** (`#3A6FA5`) — Single accent adjusted for WCAG AA contrast on light frost.

---

## 3. Typography Rules

`Inter` and generic serif fonts (`Times New Roman`, `Georgia`, `Garamond`) are strictly banned. Software utility UIs use a crisp geometric sans + technical monospace pairing.

- **UI Sans:** `Geist`, `-apple-system`, `BlinkMacSystemFont`, `"PingFang SC"`, sans-serif
  - **Panel Search Input:** `15px` / `400` weight, tracking `-0.01em`, single-line.
  - **Row Primary Preview:** `13.5px` / `450–500` weight, line-height `1.4`, max 2 lines clamped with clean ellipsis.
  - **Section Headers (Settings):** `12px` / `600` weight, tracking `0.04em`, Mist Slate (`#9AA3B2`).
  - **Inspector Body:** `13px` / `400` weight, relaxed line-height `1.6`, max `65ch` readable measure.
- **Technical Mono:** `Geist Mono`, `"SF Mono"`, `ui-monospace`, monospace
  - Used for all **timestamps**, **item counts**, **image dimensions**, **file sizes**, **code snippets**, **keyboard shortcut keycaps (`⌘P`, `⌘⌫`, `↵`)**, and **bundle identifiers** (`com.1password.1password`).
  - Enforces tabular numerals (`font-variant-numeric: tabular-nums`) so metadata columns never jitter.

---

## 4. Component Stylings

### Liquid Glass Floating Shell (Main Panel)
- **Dimensions:** `760px × 520px` (compact floating utility), generously rounded `22px` outer corners (`rounded-[22px]`) matching macOS continuous curvature.
- **Optical Stack:**
  1. Native macOS `NSVisualEffectView` backdrop (`WindowBackgroundAppearance::Blurred` in GPUI).
  2. Semi-transparent tinted glass fill (`rgba(22, 25, 31, 0.62)`).
  3. 1px outer hairline border (`rgba(255, 255, 255, 0.14)`) + 1px inner top specular highlight (`inset 0 1px 0 rgba(255, 255, 255, 0.22)`).
  4. Diffused ambient shadow tinted to background hue (`0 28px 70px rgba(10, 14, 22, 0.48), 0 2px 10px rgba(10, 14, 22, 0.24)`).
- **Window Chrome:** Borderless / unified custom header inside the glass shell (no heavy opaque titlebar bar breaking the glass continuity).

### Search Bar & Filter Capsule Header
- **Search Well:** Full-width recessed glass capsule (`height: 44px`, `border-radius: 13px`), leading 1.5px monochrome search glyph, live input, trailing item counter pill (`Geist Mono`) and minimalist settings gear icon button (`32px × 32px` hit area, circular glass hover).
- **Focus State:** 1px Glacier Cobalt border (`rgba(76, 130, 184, 0.65)`) + subtle inner tint (`rgba(76, 130, 184, 0.08)`). No outer neon bloom.
- **Type Filter Pills:** Compact horizontal pill strip directly beneath search (`全部`, `置顶`, `文本`, `图片`, `链接`, `文件`). Active pill uses translucent liquid highlight with crisp top specular edge; inactive pills stay transparent until hovered.

### History Stream Rows (Left Pane)
- **No heavy nested cards:** Rows sit directly on the glass shell separated by subtle spacing (`4px` vertical gap) rather than thick bordered boxes.
- **Row Anatomy:**
  - Leading type glyph or `44px × 34px` rounded (`8px`) image thumbnail with 1px inner glass frame.
  - Primary 1–2 line content preview in Porcelain Ink (`#F1F3F6`).
  - Compact metadata line in Mist Slate (`#9AA3B2`) + `Geist Mono`: source app name, relative time, and a subtle Glacier Cobalt dot when pinned (never emoji pins).
- **Selection State:** Smooth glass capsule (`rgba(76, 130, 184, 0.20)`), 1px border (`rgba(76, 130, 184, 0.48)`), inner top highlight (`rgba(255, 255, 255, 0.16)`), and subtle `1px` tactile compression on click/confirm.

### Live Preview Inspector (Right Pane)
- **Purpose:** Eliminates guesswork before pasting long text, code blocks, URLs, files, or screenshots.
- **Structure:**
  - **Top Stage:** Recessed Frosted Well (`border-radius: 14px`, `padding: 16px`) showing full scrollable text, monospace code block, crisp scaled image preview, or structured file path card.
  - **Metadata Grid:** Clean 2-column key-value list (来源应用, 复制时间, 内容类型, 字符数/尺寸, 使用次数) using hairline top dividers and `Geist Mono` values.
  - **Action Dock:** One primary Glacier Cobalt pill CTA (`复制并粘贴 ↵`), paired with restrained ghost icon-buttons for `置顶 (⌘P)` and `删除 (⌘⌫)`.

### Keyboard Hint Footer
- Slim `34px` translucent bottom rail separated by a `1px` hairline divider (`rgba(255, 255, 255, 0.08)`).
- Displays physical frosted glass keycaps (`↑↓`, `↵`, `⌘P`, `⌘⌫`, `⌘,`, `Esc`) in `Geist Mono` (`11px`) with concise action labels.

### Settings Sheet (Liquid Glass Preferences)
- Same Smoked Glass Shell (`560px × 640px`, `20px` radius) with grouped frosted glass sections (`通用`, `快捷键`, `历史管理`, `隐私与忽略名单`).
- **Toggles:** Pill-shaped liquid switches (`42px × 24px`) with tactile white thumb + subtle inner shadow; ON track uses Glacier Cobalt (`#4C82B8`).
- **Hotkey Recorder:** Frosted keycap button that pulses with a gentle Glacier Cobalt border while recording.
- **Empty & Loading States:** Composed monochrome glass wireframe illustration for empty search/history; directional light-sweep skeletal shimmer for async image decode (no circular spinners).

---

## 5. Layout Principles
- **Asymmetric 2-Pane Split (`58% / 42%`):** Left pane (`440px` at default `760px` width) holds the searchable vertical stream; right pane (`320px`) holds the live inspector and action dock. Separated by a `1px` vertical glass hairline.
- **Compact Mode Collapse (`< 620px`):** If the user resizes the panel narrow, the right inspector collapses cleanly and the stream expands to 100% width with zero horizontal overflow.
- **Strict Spatial Separation:** No floating text over images, no overlapping badges, no 3-column equal card grids.
- **Generous Optical Breathing Room:** `14px` outer shell padding, `12px` section gaps, minimum `36px` interactive row height (and `44px` touch/click targets on primary controls).

---

## 6. Motion & Interaction
- **Spring Physics Default:** `stiffness: 100, damping: 20` (CSS approximation: `cubic-bezier(0.22, 1, 0.36, 1)`, duration `180ms–240ms`). No linear easing.
- **Panel Entrance:** Subtle `scale(0.975) -> scale(1)` + `opacity(0 -> 1)` over `160ms` so the panel feels like it condenses out of air right at the cursor.
- **Staggered List Cascade:** First 8 visible rows reveal with `18ms` incremental stagger on panel open (capped at `140ms` total so keyboard users are never delayed).
- **Perpetual Micro-Interaction:** Subtle ambient specular glint slowly breathing along the active search focus ring or hotkey recorder border (`opacity` / `transform` only).
- **Performance Rule:** Animate exclusively `transform` and `opacity`. Never animate `width`, `height`, `top`, `left`, or blur radius per frame.

---

## 7. Anti-Patterns (Strictly Banned)
- **No emojis anywhere** in UI chrome (replace `📄`, `⚙`, `📌`, `✕` with crisp `1.5px` monochrome vector SVGs).
- **No `Inter` font** and no generic serifs.
- **No pure black (`#000000`)** backgrounds or harsh opaque `#1d1d24` flat blocks.
- **No AI purple/magenta/cyan neon glows** or outer box-shadow halos on buttons.
- **No 3-column equal card grids** or heavy bordered cards inside every list row.
- **No fabricated metrics or fake telemetry** (never display invented percentages or latency numbers).
- **No filler UI copy** ("Elevate your workflow", "Seamless", "Scroll to explore").

---

## 8. Rust + GPUI Implementation Mapping
To translate this Liquid Glass design directly into `clipboard-gpui`:
1. **True macOS Backdrop Blur:** Set `window_background: WindowBackgroundAppearance::Blurred` in `WindowOptions` and remove the opaque titlebar (`titlebar: None` or transparent unified titlebar with `appears_transparent: true`), letting `NSVisualEffectView` render live desktop refraction behind the `NSPanel`.
2. **Specular Glass Surfaces in GPUI:** Use `hsla` / `rgba` semi-transparent fills (`rgba(0x16191f9e)`) combined with `border_1()`, `border_color(rgba(0xffffff1a))`, and `rounded(px(22.0))` on the root container.
3. **Top Specular Rim:** Add a `1px` top highlight element (`h(px(1.0)).bg(rgba(0xffffff38))`) inside the clipped rounded shell to reproduce the liquid-glass top caustic edge.
4. **Vector Icons:** Bundle minimal monochrome SVG assets (`search.svg`, `pin.svg`, `settings.svg`, `trash.svg`, `file.svg`, `link.svg`, `image.svg`, `copy.svg`) via GPUI's `svg()` element instead of Unicode emojis.
5. **Asymmetric Split View:** Replace the single vertical list in `ClipboardView::render` with an `h_flex()` split (`w_3_5()` scrollable list + `w_2_5()` live preview inspector + footer keycap rail).