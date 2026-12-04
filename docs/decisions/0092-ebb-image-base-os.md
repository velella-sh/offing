# 0092. Report Ebb's reviewed base operating systems in image lineage

Status: Accepted

Read the official image table shipped in the installed Ebb package. The
table is pinned by that package version. Offing's separately selected signed
data bundle still supplies lifecycle rules and their dates.

The existing optional `baseOs` field keeps its `"no-data"` value for
unmatched official images. A known result adds the OS release, optional
codename, Package URL, and source repository, commit, and path. When an image
has a digest, Ebb must match the tag and digest together. Include the
matching digest evidence in the report. Leave local build producers and
non-official images to the existing lineage logic. A base OS record is
context for a link, so its presence leaves the link's existing lifecycle
result and finding evidence intact.
