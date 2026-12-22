---
layout: default
title: "VFA Desktop"
permalink: /docs/desktop/
---

# VFA Desktop

VFA Desktop is the native GPUI application over the same engine as the
`vfa-tui` terminal UI. It is in early development: it loads a checkout's
catalog and lets you search, filter and inspect it. Build and test commands,
native scenarios and limits are in
[`tools/vfa-desktop/README.md`](https://github.com/{{ site.repository }}/blob/master/tools/vfa-desktop/README.md).

## Screenshots

The Desktop's own native test drew these on Windows 11 at 150% scale with the
`screenshots` scenario. The images come from GPUI's renderer inside the test
process, not a screen capture. The catalog is the engine's test fixture plus
one agent.

The checkout path holds the local user name, so it is masked: **the dark boxes
with an orange border are redactions, not part of the application.** The
1280x800 views are downscaled from 1920x1200 to 1600x1000; the narrow view is
960x600.

### Empty start

![Empty start: no checkout selected]({{ '/static/img/desktop/empty-start.png' | relative_url }})

### Catalog: Agents

![The catalog's Agents with one agent's details]({{ '/static/img/desktop/catalog-agents.png' | relative_url }})

### Filters in use

A search text and a provider are chosen. The filter note under the controls
shows only on Providers or with no agents loaded, so this view shows the
search text, the chosen provider and the enabled Clear filters instead.

![A search text and a provider chosen]({{ '/static/img/desktop/filters-in-use.png' | relative_url }})

### Narrow window

At 640x400 the list and details stack in one column.

![A 640x400 window: the list and details stack]({{ '/static/img/desktop/narrow.png' | relative_url }})

## What the images show

They show GPUI's drawn frame in the Light theme: what the test process
painted. The application itself is built to follow the OS appearance. They do not
show the window frame, the taskbar or what the compositor displayed. The
same run checks that the sidebar's shield mark matches the site's
`favicon.svg` drawn at the same size, and that neither an empty part of the
sidebar nor the mark drawn without its chevron matches it.
