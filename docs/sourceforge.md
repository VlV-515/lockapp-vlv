# SourceForge Mirror

[SourceForge](https://sourceforge.net/projects/lockapp-vlv/) has the same files as GitHub Releases, never a separate build.

## Prepare

```bash
./scripts/prepare-sourceforge-release.sh
```

Leaves the ZIP, its checksum and the release notes in `dist/sourceforge/v2.0.0/`.

## Publish

```bash
./scripts/publish-sourceforge.sh <username>
```

Checks the ZIP and uploads the folder. SourceForge asks for the password. The files can also be uploaded from the **Files** page of the project, in a folder with the name of the version.

Then, in **Files**, mark the ZIP as the default download for Mac, and check that the checksum of the downloaded file matches.

Limits of the project page: 70 characters for the summary, 1000 for the description and 6 screenshots.
