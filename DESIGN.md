# Cine NSH — Design System & Motion Inventory

This document defines the visual tokens, component boundaries, and required Motion Inventory for **Cine NSH** (`io.github.dongfengweixiao.cine_nsh`), aligned with the Native Shell (NSH) Design Guides, `nsh-longbridge`, and `nsh-icon`.

## Target Platforms

- **Desktop (Linux / macOS / Windows)**: Pointer-first compact controls, keyboard shortcuts + full Tab/Arrow/Escape navigation, client-side OSD title bar over video.

## Layer Boundaries

- **Styled Controls (`nsh-longbridge`)**: `Button`, `Toggle`, `Switch`, `Dialog`, `AlertDialog`, `Sheet`, `DropdownMenu`, `ContextMenu`, `Popover`, `Select`, `NumberInput`, `Slider` (volume), `Input` / `InputGroup`, `Kbd`, `Empty`, `Badge`, `DescriptionList` / `Item`, `Spinner`, `Tooltip`, `Toaster` / `toast()`.
- **Specialized Controls (`nsh_base` / `nsh_core`)**:
  - Media seek timeline (chapter ticks, A-B loop marks, hover preview) on `nsh_base::slider()`.
  - Cross-platform subtitle color picker on `nsh_base::color_picker()` + `color_area()` + `color_slider()` + `color_field()` + `color_eye_dropper()`.
  - Virtualized playlist & watch history on `nsh_core::prelude::list()`.
- **App Compositions (`src/ui/`)**: OSD header/playback bar, video options rows, start page, media dialogs.
- **Icons (`nsh-icon` + `nsh-icon-lucide`)**: Unified Lucide vector icons inheriting text color; no text glyphs or emoji as icons. Only the Cine NSH app logo (and optional specialized A-B loop / over-amplification vector glyphs) remain app-owned SVGs.

## Design Tokens

Applied via `provide_theme_scope_with(CINE_TOKENS.clone(), Some(ThemeAppearance::Dark))` in `src/ui/theme.rs`:

- **Surfaces**: `background` `#050506`, `card` `#222226`, `popover` `#19191B`, `secondary` `#262628`, `muted` `#262628`, `border` `rgba(255,255,255,0.10)`.
- **Foregrounds**: `foreground` `#E5E5E5`, `muted-foreground` `#A8A8AE`.
- **Accents**: `primary` `#3584E4`, `primary-foreground` `#FFFFFF`, `destructive` `#E01B24`, `destructive-foreground` `#FFFFFF`.
- **Geometry & Density**: `radius` `10px`, `control-height` `32px`.
- **Host Conventions**: `toast-placement = BottomCenter`, `dialog-header-align = Center`, `menu-shortcut-visible = On`.

## Motion Tokens

| Token | Duration | Usage |
|---|---|---|
| `MOTION_INSTANT` | `120ms` | Hover wash, focus/border/color shifts |
| `MOTION_FAST` | `180ms` | Button press settle, OSD fade, tooltip fade |
| `MOTION_BASE` | `240ms` | Popover/menu exit, badge fade, glyph transition |
| `MOTION_SLOW` | `360ms` | Dialog/sheet entrance reveals |

## Motion Inventory

| Screen / Surface | State Change | Tool & Tokens | Reduced Motion |
|---|---|---|---|
| **All Controls** | Hover wash & press feedback | `nsh-longbridge` built-in transitions (`120–180ms`, press scale `0.97`) | Instant color change, `scale = 1.0` |
| **OSD Header & Playback Bar** | Auto-show / auto-hide during playback | `.transition_opacity()` (`MOTION_FAST`, `180ms`) on persistent views + `pointer_events` toggle | Instant show/hide |
| **Playback / Loading Spinner** | Buffering / file loading / playlist loading | `nsh_longbridge::spinner()` UI-thread native spin | Static / pulse fallback (`reduce_motion()`) |
| **Center Status Badge** | Play/Pause, Mute, Subtitles flash | `.transition_opacity()` (`MOTION_BASE`, `240ms`) | Instant appear/disappear |
| **Seek-Bar Hover Preview** | Moving pointer along timeline | Continuous in-place update (`left`, `seekTime`, time text); zero unmount/remount | Same (instant in-place tracking) |
| **Menus & Popovers** | OpenMenu, MainMenu, Tracks, Chapters, Volume, Options, ContextMenu | `nsh-longbridge` `DropdownMenu` / `ContextMenu` / `Popover` entrance & exit | Instant appear/disappear |
| **Dialogs & Confirmations** | Open URL, Watch History, Preferences, Shortcuts, About, Clear History AlertDialog | `nsh-longbridge` `Dialog` / `AlertDialog` scrim fade + panel zoom/rise | Instant appear/disappear |
| **Playlist Sheet** | Open / close bottom sheet | `nsh-longbridge` `Sheet` bottom slide + swipe-to-dismiss | Instant appear/disappear |
| **Toasts** | Session saved, Screenshot saved, Shuffle/Loop, Undo | `nsh-longbridge` `Toaster` bottom-center slide & spring stack | Instant appear/disappear |
| **Playlist / History Rows** | Virtual scrolling & filtering | Native `list()` recycling; no per-row re-entry animation on ticks/recycles | Same |
