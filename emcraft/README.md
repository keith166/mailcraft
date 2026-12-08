# EM Craft

A personal build of [MailCraft](https://github.com/UCSLabs/mailcraft) with one addition: the
**EM Craft** interface theme, a bright white light look with soft hairlines, roomy rows and
rounded controls. Choose it in **File › Options › General › Interface theme › EM Craft**.

This is not an official MailCraft build and is not supported by the MailCraft project.

## How it stays up to date

`.github/workflows/emcraft.yml` runs once a day. When MailCraft publishes a new release, it takes
that release's code, applies `emcraft/emcraft.patch`, builds the Windows installer, and publishes
it under this repository's **Releases** as `emcraft-<version>`. The installer is unsigned, so
Windows may warn when it is run (More info › Run anyway).

If a MailCraft release changes the theme code so much that the patch no longer applies, the run
fails and GitHub emails the repository owner; the patch then needs updating.

## Files

- `emcraft/emcraft.patch`: the theme, as a change to MailCraft's code (`crates/ui-egui/src/theme/emcraft.rs`
  plus a few lines registering it). The same change is committed to this repository's code.
- `.github/workflows/emcraft.yml`: the daily check and build.

MailCraft's own workflows were removed from this copy so that they don't run here.
