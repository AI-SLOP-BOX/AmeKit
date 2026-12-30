# Nami (AmeUI Mobile Browser Chrome Prototype)

`nami.ame` is the `AmeUI` dogfooding prototype for the **Nami** mobile browser chrome (`390x844` baseline, 21 KB, 20 screens/sheets).

## Screens / Sheets (20 total)
- **Home** (`show_home = true`): search/URL bar, quick shortcuts (`GitHub`, `YouTube`, `X`, `MDN`), `Private` badge
- **Web Surface** (`show_home = false`): `NativeSurfaceSlot` placeholder for GeckoView / WebView (`#810`), Back / Forward / Reload bar
- **Find in Page** (`show_home = false`, `show_find = true`)
- **Tab Switcher** (`show_tabs = true`): workspace switch (`個人` / `仕事`), tab search (`tab_query`), new tab, links to Recently Closed & Archive
- **Recently Closed Tabs** (`show_recently_closed = true`): one-tap restore
- **Archive** (`show_archive = true`): auto-archived tabs & restore
- **History** (`show_history = true`): bookmarks link, clear history
- **Bookmarks** (`show_bookmarks = true`)
- **Downloads** (`show_downloads = true`)
- **Reading List** (`show_reading_list = true`): offline saved pages
- **Glance / Peek** (`show_glance = true`): ephemeral link preview without adding a tab
- **Extensions** (`show_extensions = true`): WebExtensions list (GeckoView / Orion style)
- **Site Info** (`show_site_info = true`): HTTPS status, blocked tracker count, link to site permissions
- **Site Permissions** (`show_permissions = true`): camera, mic, location, notifications
- **Passwords / Autofill** (`show_passwords = true`)
- **Search Engine Picker** (`show_search_engines = true`): DuckDuckGo / Brave / Kagi / Startpage
- **Clear Browsing Data** (`show_clear_data = true`): cookies, cache, history, site data
- **Unified Menu Sheet** (`show_menu = true`): URL editor, Copy / Reload / Share, Private / Pin / Find, Translate / Archive / Settings, Reader / Extensions, Split View / Desktop Site, Page Zoom (`page_zoom`), Save PDF / Add to Home / Site Info
- **Settings Sheet** (`show_settings = true`): search engine, local translation (`PLaMo (GGUF)`), auto-archive (`archive_after`), tracker/cookie/autoplay blocking, one-handed toolbar mode (`toolbar_side`), site permissions, passwords, reading list, clear data, About, Firefox sync
- **About** (`show_about = true`): Nami / GeckoView / AmeUI version info

## Verification (Windows 11 `amec.exe`)
```powershell
amec.exe doctor nami.ame --format text
amec.exe measure nami.ame --width 390 --height 844 --assert-no-missing-glyphs --assert-a11y-complete --assert-no-jitter --assert-pixel-snapped --assert-no-ellipsis --assert-no-unexpected-multiline --output summary
```

## Remaining `AmeUI` Blockers for Real GeckoView APK
- **#810**: `NativeSurfaceSlot` (`src/native_embed.rs`)
- **#811**: Soft keyboard IME inset (`src/platform/native_dialogs_and_safe_area.rs:220-395`)
- **#813**: Carousel scroll-snap & depth transforms
- **#904**: `--probe-ime` discarding emitted `ActionValue::Text` (`src/bin/amec/measure_ime_assertions.rs:246-267`)
- **#980**: Default `Button` / `TextField` below 44dp touch-target floor (`src/bin/amec/measure/quality_audits.rs:300-335`)
