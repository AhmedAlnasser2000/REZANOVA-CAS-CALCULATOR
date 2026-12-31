# Release provenance checklist

For every release tag. The author does the signing and publishing steps; agents only prepare release notes and files.

1. **The tag:** a signed annotated tag made by the author (`git tag -s vX.Y.Z -m "REZANOVA CAS vX.Y.Z"`).
2. **The GitHub Release:** published by the author ([release process](release-process.md)).
3. **Zenodo:** add the release as a **new version** of the existing record, so that the DOI in the README keeps pointing to the newest one. This is done by hand: the repository has no Zenodo webhook (checked 2026-12-30), so publishing on GitHub does not archive anything there.
4. **Software Heritage:** submit the repository URL at https://archive.softwareheritage.org/save/.
5. **`CITATION.cff`,** in a small pull request after steps 3 and 4: `version` and `date-released` match the tag, with the new DOI and SWHID. Record both in the release notes as well.
6. **Packages:** confirm that `LICENSE` and `TRADEMARK.md` ship in any package published to crates.io or npm.
