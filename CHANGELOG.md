# Changelog

## Unreleased

- The servo image and the tinyboot bootloader, built per board revision from its board config.
- Board configs for osc-dev-v006 Rev. 2A and Rev. 3A and osc-sg90-v006 Rev. 1A.
- `cargo xtask` to build, check and flash the images of one board revision, and the image build script.
- Each image names its board revision: the bootloader accepts only an app built for the same revision (compatibility key `<board>/<revision>`), and the servo reports the revision as its hardware revision (`0x2A` for Rev. 2A). A Rev. 2A bootloader written before this release holds the key `osc-dev-v006` and refuses the new apps; write the new bootloader over the WCH-LinkE once.
