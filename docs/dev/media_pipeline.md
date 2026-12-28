# Media Pipeline

How media gets from a designer's file to a machine that plays it. Future work, outside the current slice.

Pathway for media/content provided by the user to get to FABLE and then all other systems connected to FABLE for preview or playback.

## Applications

| App | Role | Receives |
| --- | --- | --- |
| Ingest server | Receives originals, encodes, makes proxies, keeps the version catalogue. Runs standalone or alongside FABLE/LOOM. | Originals |
| FABLE | Writes to media objects/show files maintaining version lists and distributes proxies (maybe with help of ingest server to avoid load if its diffent. option switch) | Originals + Renditions + Proxies |
| LOOM | Allows importing media using the UI, which then transfers the media to the ingest server along with any metadata provided by user on import | Proxies |
| DREAM | Uses proxies for lighter weight rendering of scene and preview. | Proxies |
| LANTERN / CHORUS | Media is stored in a per device/machine cache (shared between apps on that machine) with instructions for what is | Renditions | 

## Where Files Live

| Place | Owner | Contents |
| --- | --- | --- |
| Source | User | Originals, pointed at or dropped in a watch folder |
| Store | Ingest server | Originals, encoded renditions, proxies |
| Cache | Each machine | Read-only renditions shared by every app on that machine |

The show folder holds only `media/<id>.json`. All media is stored in caches on the machine which may be accessed by apps. This requires systems be aware of machine/distribution so that duplicates are not created, and if ingest/FABLE/LOOM/LANTERN all live on one machine no transfers are required. 

## Versions and Renditions

* **Version**: a content revision from the designer, identified by the hash of the original.
* **Rendition**: a file derived from a version (e.g. video files use HAP, HAPQ, HAP Alpha, proxy), Each version id is the files hash to avoid conflict and allows for checking for errors/corruption.

Re-encoding at a new quality makes a new rendition, not a new version. Originals are always kept, so renditions are never made from other renditions.

## Ingest

* [ ] Import by pointing at a file in LOOM or dropping it in a configured watch folder.
* [ ] Wait until a watched file has stopped growing before starting.
* [ ] Encode video to HAP, with alpha when the source has it. The show sets the default quality (HAP or HAPQ).
* [ ] Generate proxies.
    - [ ] Video proxied as h.264 at reasonable preview dimensions (configurable)
    - [ ] Image proxied as jpg or png at reasonable preview dimensions (1k/2k)
    - [ ] Audio proxies (possibly stereo mixdowns of multiwave/multitrack or from lossless formats to mp3 or other web friendly audio formats to minimize size and overhead. #NEEDS_RESEARCH)
* [ ] Same filename as an existing item becomes a new version automatically.
* [ ] Similar filename (version number or date) is raised as a concern for confirmation.
* [ ] Concerns surface in FABLE, LOOM and the ingest web interface.

## Ingest to Fable Handshake

1. Ingest offers a finished version through the FABLE API.
2. FABLE accepts it and records it to the show file.
3. FABLE confirms, and ingest marks it consumed.

Accept is idempotent by hash, so a retry after a crash cannot create a duplicate. Only FABLE writes `media/<id>.json`.

## Versioning

| State | Meaning | Triggered by | Recorded in |
| --- | --- | --- | --- |
| Accepted | FABLE knows the version exists and is prepared to distribute it | Ingest handshake | FABLE |
| Staged | Proxies and Renditions have been distributed to machine caches | User push | That machine's cache |
| Pinned | The show plays this version | User switch | `media/<id>.json` |

* A new version never becomes pinned automatically.
* "Update available" is computed: the newest accepted version differs from the pin.
* Switching can be done per item in the media pane, or for all media at once. Switching all is one edit and one undo step.
* [ ] Switching warns or refuses if the version is not staged on every machine that needs it.
* [ ] Preview before pushing uses the proxy, so it needs no full transfer.

## Transfers

Nothing moves to a machine until a user pushes it. The new versions are new files, so files potentially in use are not replaced/modified causing playback issues or crashes.

| Mode | Behavior |
| --- | --- |
| None | Default. Transfers only on an explicit push. |
| Background | Rate limited. Pauses when the target is busy. |
| Full | As fast as possible. For prep days. |

* [ ] The receiving machine has the final say. A show-locked machine refuses transfers whatever mode was requested.
* [ ] Rate limits cover disk writes as well as network, since writing to the playback drive can drop frames.

## Machine Cache

* One cache per machine, shared by every app on it.
* Keyed by content hash, not by show ID, since show IDs are only unique within a show.
* Files are written to a temp name, verified against the hash, then renamed into place.

## Open Questions

* Who owns cache eviction, and how does it avoid deleting a file another app has open (this fails on Windows)?
* Do versions get an ID from the show's pool and a prefix, or is the hash enough?
* Store layout on the ingest server, and how its storage is capped given originals are never deleted.
* Which machines need which renditions, and where is that decided?
* What does a show do when it is opened with no ingest server reachable?
