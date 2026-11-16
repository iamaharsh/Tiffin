# API Coverage — Tauri updater plugin (tauri-plugin-updater 2.14) and GitHub Releases

> Full coverage by default. Opt-outs are explicit, reasoned decisions.

| capability | decision | reason |
|---|---|---|
| updater.check | INTEGRATE | |
| updater_builder.timeout | INTEGRATE | |
| plugins.updater.pubkey (minisign verification) | INTEGRATE | |
| plugins.updater.endpoints (static latest.json) | INTEGRATE | |
| plugins.updater.windows.installMode | INTEGRATE | |
| Update.version | INTEGRATE | |
| Update.body (release notes) | INTEGRATE | |
| Update.download_and_install | INTEGRATE | |
| Update.date (pub_date) | OPT-OUT | not needed: the UI-SPEC banner and About show no release date |
| Update.download with progress callback | OPT-OUT | not needed: the UI-SPEC installing state is indeterminate (spinner and text), no progress bar was asked for |
| Update.install as a separate step | OPT-OUT | not needed: one call after the snapshot keeps snapshot and install in the same command |
| updater_builder.version_comparator | OPT-OUT | explicitly out of scope: the default greater-than check refuses downgrades, which is the security property wanted |
| updater_builder.endpoints (runtime override) | OPT-OUT | explicitly out of scope: one fixed endpoint (D-09); hosting on tiffin.fyi is a deferred idea |
| updater_builder.header (custom request headers) | OPT-OUT | not needed: public GitHub release assets need no authentication |
| updater_builder.proxy | OPT-OUT | not needed: the plugin's default system-proxy feature already follows the Windows proxy |
| updater_builder.target | OPT-OUT | not needed: the bundle is NSIS only, and latest.json is generated with updaterJsonPreferNsis |
| updater_builder.on_before_exit | OPT-OUT | not needed: every library and diary change is written atomically when it happens, so nothing is pending at exit |
| plugins.updater.windows.installerArgs | OPT-OUT | not needed: the default passive mode is the documented behaviour the UI-SPEC copy describes |
| JavaScript API (@tauri-apps/plugin-updater) | OPT-OUT | explicitly out of scope: its current npm version was flagged SUS by the legitimacy check, and the Rust-only design keeps capabilities at core:default |
| tauri-plugin-process relaunch | OPT-OUT | not needed: the Windows installer relaunches the app after an update |
| GitHub Releases latest asset (/releases/latest/download/latest.json) | INTEGRATE | |
| GitHub Release creation and asset upload (tauri-action) | INTEGRATE | |
| tauri-action uploadUpdaterJson / updaterJsonPreferNsis | INTEGRATE | |
| GitHub draft and prerelease channels | OPT-OUT | explicitly out of scope: no update channels (D-08, UI-SPEC A8); drafts are not served as latest |
| GitHub REST API (gh, release queries) | OPT-OUT | not needed: the app reads only the static latest.json, and gh is not installed |
