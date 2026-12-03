# Release provenance checklist

For every release tag. The author does the signing and publishing steps; agents only prepare release notes and files.

1. **`CITATION.cff`:** its `version` and `date-released` match the tag.
2. **The tag:** a signed annotated tag made by the author (`git tag -s vX.Y.Z -m "REZANOVA vX.Y.Z"`).
3. **The GitHub Release:** publishing it makes Zenodo archive the release and mint its DOI.
4. **Software Heritage:** submit the repository URL at https://archive.softwareheritage.org/save/, and record the SWHID and DOI in the release notes.
5. **Packages:** confirm that `LICENSE` and `TRADEMARK.md` ship in any package published to crates.io or npm.
