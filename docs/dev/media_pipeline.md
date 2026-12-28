# Media Pipeline

How media gets from a designer's file to a machine that plays it. Future work, outside the current slice.

Pathway for media/content provided by the user to get to FABLE and then all other systems connected to FABLE for preview or playback.

## Applications

| App | Role | Receives |
| --- | --- | --- |
| Ingest server | Receives originals, encodes, makes proxies, keeps an inventory/history. Runs standalone or alongside FABLE/LOOM. | Originals |
| FABLE | Writes to media objects/show files maintaining version lists and distributes proxies (maybe with help of ingest server to avoid load if its different. Option switch) | Originals + Renditions + Proxies |
| LOOM | Allows importing media using the UI, which then transfers the media to the ingest server along with any metadata provided by user on import | Proxies |
| DREAM | Uses proxies for lighter weight rendering of scene and preview. | Proxies |
| LANTERN / CHORUS | Media is stored in a per device/machine cache (shared between apps on that machine) | Renditions |

## Where Files Live

| Place | Owner | Contents |
| --- | --- | --- |
| Source | User | Originals, pointed at or dropped in a watch folder |
| Store | Ingest server | Originals, encoded renditions, proxies |
| Cache | Each machine | Read-only renditions shared by every app on that machine |

The show folder holds only `media/<id>.json`. All media is stored in caches on the machine which may be accessed by apps. This requires systems be aware of machine/distribution so that duplicates are not created, and if ingest/FABLE/LOOM/LANTERN all live on one machine no network transfers are required.

> [!NOTE]
> Same machine ingest and output may allow a `MOVE` instead of `COPY` of the file from ingest rendition location to the cache, improving performance and time for local operations.

## Versions and Renditions

* **Version**: a content revision from the designer, identified by the hash of the original.
* **Rendition**: a file derived from a version (e.g. video files use HAP, HAPQ, HAP Alpha, proxy)

Re-encoding at a new quality makes a new rendition, not a new version. Originals are always kept, so renditions are never made from other renditions. If multiple renditions (different qualities/sizes) of a version exist, the user can choose which rendition to use on screen. Allows A/B testing of performance vs quality.

## Ingest

* [ ] Import by pointing at a file in LOOM or dropping it in a configured watch folder.
* [ ] Wait until a watched file has stopped growing before starting.
* [ ] Encode video to HAP, with alpha when the source has it. The show sets the default quality (HAP or HAPQ).
* [ ] Generate proxies.
    - [ ] Video proxied as `H.264` at reasonable preview dimensions (configurable)
    - [ ] Image proxied as `.jpg` or `.png` at reasonable preview dimensions (1k/2k)
    - [ ] Audio proxies (possibly stereo mix downs of multi wave / multi track or from lossless formats to `.mp3` or other web friendly audio formats to minimize size and overhead. #NEEDS_RESEARCH)
* [ ] Same filename as an existing item becomes a new version automatically.
* [ ] Similar filename (version number or date) is raised as a concern for confirmation.
* [ ] Concerns surface in FABLE, LOOM, and the ingest web interface.

## Ingest to Fable Handshake

1. Ingest offers a finished version through the FABLE API.
2. FABLE accepts it and records it to the show file.
3. FABLE confirms, and ingest marks it consumed.

Accept is idempotent by hash, so a retry after a crash cannot create a duplicate. Only FABLE writes `media/<id>.json`.

## Versioning

| Media Version Status | Meaning |
|---|---|
| Accepted | Fable has accepted the version and the files are ready to transfer |
| Staged | Renditions have been transferred and are ready to be used |
| Pinned | This version is the current media source + resolution + format and will be used for playback, must be manually pinned, no auto replacements. |

**Version Distribution**
| On State | Action |
| --- | --- |
| Accepted | Proxies are distributed to all machines, priority on LOOM and DREAM |
| Staged | Renditions are pushed to LANTERN / CHORUS machines |

* A new version never becomes pinned automatically.
* "Update available" is computed: the newest accepted version differs from the pin.
* Switching can be done per item in the media pane, or for all media at once. Switching all is one edit and one undo step.
* [ ] Switching warns or refuses if the version is not staged on every machine that needs it.
* [ ] Preview before pushing uses the proxy, so it needs no full transfer.

## Transfers

File transfers can cause performance hits which may be undesirable while working with a show. To reduce the likelihood of interruption FABLE may decide which machine that currently holds new renditions will be the source of the transfer. If the Ingest server is busy with transcoding, it may come from FABLE, or even a dedicated media storage drive like a `NAS` for file server.

- Data is transferred over the secured pipe byte for byte between machines, avoiding users having to set up file shares or other frustrating network setup.
- Different types of media may have different transfer rules, for example:
    - Proxies may auto transfer to LOOM and DREAM machines, but not LANTERN or CHORUS.
    - Renditions + Proxies may only transfer to LANTERN or CHORUS on user push.
    - Originals may be backed up to storage (replicated backup) only when show is in a non-run mode.
- All transfers will be resemble so they may be paused if the machine being transferred to or from becomes active and the transfer would interfere with playback.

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
* When creating a full backup with originals should the user be able to filter the size to avoid packing super large files, with a list of skipped files included in the backup logs?
