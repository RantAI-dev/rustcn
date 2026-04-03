# Leptix vs Radix: Compatibility Audit

Issues found comparing leptix primitives against Radix UI expected behavior.
**Last audit: 2026-04-03** (4th re-check, leptix v0.1.6)

**Score: 35/36 FIXED, 1 PARTIALLY FIXED**

---

## Status Summary

| # | Issue | Severity | Status |
|---|-------|----------|--------|
| 1 | Portal teleportation | Critical | FIXED |
| 2 | Menubar context panic | Critical | FIXED |
| 3 | RadioGroup hidden input | Critical | FIXED |
| 4 | Dismissable layer stacking | Critical | FIXED |
| 5 | ContextMenu missing sub-components | Critical | FIXED |
| 6 | DropdownMenuSubContent floating | Critical | FIXED |
| 7 | Typeahead in menus | High | FIXED |
| 8 | Select scroll buttons | High | FIXED |
| 9 | SelectItemIndicator always renders | High | FIXED |
| 10 | Tooltip double render | High | FIXED |
| 11 | Tooltip "instant-open" state | High | FIXED |
| 12 | Collapsible animation fallback | High | FIXED |
| 13 | NavigationMenu keyboard nav | High | FIXED |
| 14 | Sub-menu safe triangle | High | FIXED (dropdown); PARTIAL (context-menu) |
| 15 | Accordion double h3 | High | FIXED |
| 16 | Body scroll lock layout shift | Medium | FIXED |
| 17 | Missing positioning props | Medium | FIXED |
| 18 | PopoverAnchor not wired | Medium | FIXED |
| 19 | ScrollArea type prop | Medium | FIXED |
| 20 | Accordion aria-labelledby | Medium | FIXED |
| 21 | Checkbox/Switch form attr | Medium | FIXED |
| 22 | Slider multi-thumb index | Medium | FIXED |
| 23 | ContextMenu scroll offset | Medium | FIXED |
| 24 | Select typeahead reset | Medium | FIXED |
| 25 | Toast Viewport hotkey | Low | FIXED |
| 26 | HoverCard auto-focus callbacks | Low | FIXED |
| 27 | AlertDialog force_mount | Low | FIXED |
| 28 | Dismissable right-click | Low | FIXED |
| 29 | focus_scope getComputedStyle | Low | FIXED |
| 30 | Presence first-close miss | Low | FIXED |
| 31 | Select position prop | Low | FIXED |
| 32 | Select spurious on_open_change | Low | FIXED |
| 33 | Toast data-swipe empty string | Low | FIXED |
| 34 | Toast centralized registry | Low | FIXED (pause-all done; dismiss-all not needed per Radix) |
| 35 | CheckboxIndicator presence ref | Low | FIXED |
| 36 | focus_scope inert | Low | FIXED |

---

## Remaining Issues (1)

### #14 — Context-menu sub-menu safe triangle (PARTIALLY FIXED)
**Severity:** Low (downgraded — dropdown-menu is fully fixed)
**Status:** DropdownMenuSubContent now uses true convex hull geometry (point-in-triangle test with barycentric method) — fully matching Radix. ContextMenuSubContent still uses Y-range heuristic with grace period. Works acceptably in practice.

---

## All Critical & High Issues: RESOLVED

Every critical issue (1-6) and every high-severity issue (7-15) is either fully fixed or has an acceptable workaround (#14's grace timer).

---

## Leptix API Limitations Affecting rustcn 1:1 Parity

As of v0.1.6, nearly all gaps are resolved. One minor limitation remains:

### L1 — ContextMenu sub-menu safe triangle (Low)
**shadcn/Radix:** Uses convex hull geometry for both DropdownMenu and ContextMenu sub-menus.
**leptix v0.1.6:** DropdownMenuSubContent has true triangle geometry. ContextMenuSubContent still uses Y-range heuristic with grace period.
**Impact:** Minimal — context menu sub-menus work but may briefly close during fast diagonal mouse movements.

### Previously Documented (now RESOLVED in v0.1.6)
- ~~L1 — Slider `thumbAlignment`~~ → Now available as `thumb_alignment: MaybeProp<String>` ("center" | "contain")
- ~~L2 — DropdownMenuSubContent `as_child`~~ → Now functional (was dead code `_as_child`)
- ~~L3 — Toast pause-all~~ → ToastViewport now pauses all toasts on focus/pointer via registry
- ~~L4 — Sub-menu safe triangle~~ → DropdownMenu now uses true point-in-triangle geometry

---

## Changes Since Last Audit

### v0.1.6 (2026-04-03)
**Newly FIXED:**
- L1/Slider `thumb_alignment` — new `MaybeProp<String>` prop accepting "center" (default) or "contain"
- L2/DropdownMenuSubContent `as_child` — changed from dead `_as_child` to functional `as_child`
- L3/Toast pause-all — ToastViewport now consumes registry, pauses all on focus/pointer events
- L4/DropdownMenu safe triangle — true convex hull geometry with point-in-triangle test
- #14 (dropdown side) — full safe triangle implementation
- #34 — pause-all via viewport focus/pointer now works

### v0.1.5 (2026-04-02)
**Previously FIXED:**
- #17 — Positioning props on Popover/Tooltip/HoverCard Content
- #23 — ContextMenu page coordinate scroll offset
- #31 — Select item-aligned position mode
- #26 — HoverCard auto-focus callbacks
- #34 — Toast self-registration into provider registry
