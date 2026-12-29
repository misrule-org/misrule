# Media Pipeline

How media gets from a designer's file to a machine that plays it. Future work, outside the current slice.

Pathway for media/content provided by the user to get to FABLE and then all other systems connected to FABLE for preview or playback.

## Definitions

| Word | Context | Definition |
| --- | --- | --- |
| `CHORUS` | Application | Audio playback and rendering application. |
| `DREAM` | Application | Preview of current show live/blind state and previz |
| `FABLE` | Application | Server which manages the show states and orchestrates all other MISRULE applications. |
| `KILN` | Application | Server which accepts jobs to transcode and prepare media for playback by other apps. |
| `LANTERN` | Application | Video rendering and playback application |
| `LOOM` | Application | Programming console used to prepare and modify show data on `FABLE` |
| `TELLTALE` | Application | Lightweight monitoring application running on machines in the MISRULE network which communicates health status, provides restart/relaunch/shutdown capabilities and folder monitoring for media and cache status. |
| `version` | Media | A unique version of the asset/content. A new copy of a file with changes. |
| `rendition` | Media | A transcoded version of a `version` of media. |
| `variation` | Media | A `rendition` of a `version` with a different codec, resolution, or other distinct difference. |
| `pinned` | Media | The selected `version` of media which is being used in the show. |
| `HAP` | Media | A GPU accelerated codec including `HAPQ`, `HAP Alpha` |

## Principles

* FABLE holds metadata only. It never reads, stores, or relays the actual media files.
* Nothing moves without FABLE. It authorizes every job and every transfer, but the files move directly between the machines that hold them.
* KILN is a worker. It takes jobs from FABLE and knows as little as possible about the show.
* Every way of adding media is an announcement to FABLE, which decides if it is new media, a new version, or a concern.
* Play back never fails out completely. A machine missing a file uses the next best thing and lets FABLE know.

## Applications

| App | Role | Holds |
| --- | --- | --- |
| FABLE | Decides what media is, assigns IDs, sends jobs to KILN, directs transfers, and is the only app that writes `media/<id>.json` | Metadata only |
| KILN | Takes jobs from FABLE, encodes renditions, makes proxies, and keeps the originals. Runs standalone or alongside FABLE/LOOM. | Originals + Renditions + Proxies |
| LOOM | Allows importing media using the UI along with any metadata provided by the user, previews by proxy, and has the push and switch controls | Proxies |
| TELLTALE | Watches configured folders and announces new files to FABLE. Can live on the designer's machine, the KILN machine, or both. | Nothing, it only moves files |
| DREAM | Uses proxies for lighter weight rendering of scene and preview | Proxies |
| LANTERN / CHORUS | Plays renditions from the machine cache, falling back to proxies if it has to | Renditions + Proxies |

## Where Files Live

| Place | Owner | Contents |
| --- | --- | --- |
| Source | User | Originals, pointed at in LOOM or dropped in a watch folder |
| Store | KILN | Originals, encoded renditions, proxies |
| Cache | Each machine | Read-only renditions and proxies shared by every app on that machine |

The show folder holds only `media/<id>.json`. It stores no paths, a file is found by the machine's store or cache location plus its hash. This requires FABLE be aware of which machine holds what so duplicates are not created, and if KILN/FABLE/LOOM/LANTERN all live on one machine no network transfers are required.

> [!NOTE]
> Same machine ingest and output may allow a `MOVE` instead of `COPY` of the file from the KILN rendition location to the cache, improving performance and time for local operations.

Any machine can optionally be set up to hold a full copy of everything (a replica), e.g. the FABLE machine or a machine with a `NAS` as its storage location. This gives FABLE another source to transfer from when KILN is busy, and a built-in backup if a machine goes down.

## Versions and Renditions

* **Version**: a content revision from the designer, identified by the hash of the original.
* **Rendition**: a file derived from a version, defined by its format, quality, and resolution (e.g. `HAPQ` at 4k, `HAP Alpha` at 2k). Identified by its own hash.
* **Proxy**: a small rendition made for preview and as a fallback.

Re-encoding at a new quality or resolution makes a new rendition, not a new version.

* The show sets the default rendition (e.g. `HAP` or `HAPQ`, and a maximum resolution). An 8k original is brought down to the show maximum, a smaller original is never scaled up.
* If the user wants another rendition of a version they can request it, and FABLE sends KILN a job to make it.
* If multiple renditions of a version exist, the user can choose which to use on screen. Allows A/B testing of performance vs quality.
* Renditions are made from the original. If the original cannot be found the highest quality rendition may be used instead, with a warning to the user that they are making a copy of a copy.
* Each rendition records what it was made from, so the warning sticks around and it can be redone if the original turns up again.

## Adding Media

There are a couple of ways to add a file, but they all follow the same path.

1. LOOM (user import) or TELLTALE (watch folder) announces the file to FABLE with its name, size, hash, and which machine has it.
2. FABLE decides what it is and assigns the `MediaId`.
3. FABLE sends KILN a job and has the machine holding the file transfer it to KILN. If they are the same machine KILN pulls it directly.
4. KILN encodes the renditions and proxies, then reports the finished job with the `MediaId`, hashes, format, and file size.
5. FABLE accepts and records it to the show file, and KILN marks the job consumed.

Accept is idempotent by hash, so a retry after a crash cannot create a duplicate. Since the announcement includes the hash FABLE can also catch a file it already has before anything is transferred.

**How FABLE decides**

| Announced File | Result |
| --- | --- |
| Imported through LOOM | The user says if it is new media or a new version |
| Watch folder, same filename as existing media | New version, accepted automatically |
| Watch folder, similar filename (version number or date) | Concern raised for confirmation |
| Watch folder, nothing like it in the show | Asks the user if they want to import it as new media |

* [ ] TELLTALE waits until a watched file has stopped growing before announcing it.
* [ ] Concerns surface in FABLE, LOOM, and the KILN web interface.

**Proxies**

* [ ] Video proxied as `H.264` at reasonable preview dimensions (configurable)
* [ ] Image proxied as `.jpg` or `.png` at reasonable preview dimensions (1k/2k)
* [ ] Audio proxies (possibly stereo mix downs of multi wave / multi track or from lossless formats to `.mp3` or other web friendly audio formats to minimize size and overhead. #NEEDS_RESEARCH)

## Versioning

| Version State | Meaning | Recorded In |
| --- | --- | --- |
| Processing | FABLE has announced media and KILN is working on it | FABLE |
| Accepted | FABLE has accepted the version and the files are ready to transfer | `media/<id>.json` |
| Staged | Renditions have been transferred to a machine and are ready to be used. This is per machine. | That machine's cache |
| Pinned | This version and rendition is the current media source and will be used for playback. Must be manually pinned, no auto replacements. | `media/<id>.json` |

**Version Distribution**

| When | Action |
| --- | --- |
| Version is accepted | Proxies are distributed to all machines, priority on LOOM and DREAM |
| User pushes the version | Renditions are transferred to LANTERN / CHORUS machines |

* A new version never becomes pinned automatically. The designer can upload new content during a run or tech without forcing the show to use it.
* "Update available" is computed: the newest accepted version differs from the pin.
* Switching can be done per item in the media pane, or for all media at once. Switching all is one edit and one undo step.
* [ ] Switching warns or refuses if the rendition is not staged on every machine that needs it.
* [ ] Preview before pushing uses the proxy, so it needs no full transfer.

## Media Fallback

FABLE says what is desired, the pinned version and rendition, and each app handles finding the file in its own cache.

1. The requested rendition of the pinned version.
2. The closest other rendition of the pinned version.
3. The proxy of the pinned version.
4. Missing media.

* An app never falls back to a different version. The wrong content is worse than no content.
* Closest is a fixed order so every machine makes the same choice: keep alpha, prefer the next resolution down over the next one up, then match quality.
* Media with alpha skips the proxy, as `H.264` has no alpha.
* Every fallback is reported to FABLE, which puts an alert on the item in the cue and on the visualization in DREAM.
* Missing media either shows a `MISSING_MEDIA` texture or shows nothing (configurable).

## Transfers

File transfers can cause performance hits which may be undesirable while working with a show. To reduce the likelihood of interruption FABLE decides which machine currently holding the files will be the source of the transfer. If KILN is busy with transcoding, it may come from a replica or another machine's cache.

- Data is transferred over the secured pipe byte for byte between machines, avoiding users having to set up file shares or other frustrating network setup.
- All transfers are resumable so they may be paused if the machine being transferred to or from becomes active and the transfer would interfere with playback.
- Different types of media have different transfer rules:
    - Proxies auto transfer to all machines when a version is accepted.
    - Renditions follow the transfer mode below.
    - Originals are only copied to a replica when the show is not locked.

| Mode | Behavior |
| --- | --- |
| None | Default. Renditions transfer only on an explicit push. |
| Background | Renditions transfer on accept, rate limited. Pauses when the target is busy. |
| Full | Renditions transfer on accept as fast as possible. For prep days. |

* [ ] The receiving machine has the final say. A show-locked machine refuses transfers whatever mode was requested.
* [ ] Rate limits cover disk writes as well as network, since writing to the playback drive can drop frames.

## Machine Cache

* One cache per machine, shared by every app on it.
* Keyed by content hash, not by show ID, since show IDs are only unique within a show.
* Files are written to a temp name, verified against the hash, then renamed into place.

## Back up and Export

Saving a show only deals with the JSON files/metadata. A backup or export can package the media with it for moving a show and its content to another location or onto new machines. FABLE directs it, pulling each file from whichever machine has it.

| Package | Contents |
| --- | --- |
| Used | Pinned versions of media that are actually in the show |
| Pinned | Pinned versions of all media |
| Everything | All media including all versions |

* [ ] Including originals is a toggle on the export.
* [ ] Without originals the user is warned that the package will play, but new renditions would be a copy of a copy.

## Options

| Option | Scope | Values | Default |
| --- | --- | --- | --- |
| Default rendition quality | Show | `HAP` / `HAPQ` | ? |
| Maximum resolution | Show | e.g. 2k / 4k | ? |
| Proxy dimensions | Show | per media type | ? |
| Watch folders | TELLTALE machine | paths | none |
| Store location | KILN machine | path | ? |
| Cache location | Machine | path | ? |
| Transfer mode | Show | none / background / full | none |
| Show lock | ? | on / off | off |
| Replica | Machine | on / off | off |
| Missing media | Show | texture / nothing | ? |
| Package contents | Per export | used / pinned / everything | ? |
| Package includes originals | Per export | on / off | ? |

## Open Questions

* Who owns cache eviction, and how does it avoid deleting a file another app has open (this fails on Windows)?
* Do versions get an ID from the show's pool and a prefix, or is the hash enough?
* Store layout on KILN, and how its storage is capped given originals are never deleted.
* Which machines need which renditions, and where is that decided? Is the rendition choice per media item or per machine?
* TELLTALE is optional, so who watches folders on a setup without it?
* If an encode fails after FABLE has assigned a `MediaId`, what happens to the media item?
* Who sets the show lock, and is it per machine or for the whole show?
* Should the missing media option follow the show lock (texture in prep, nothing during a run)?
* Do 3D assets need a proxy (e.g. a decimated mesh) or do they go as they are?
* What does a show do when it is opened with no KILN reachable?
* When creating a full backup with originals should the user be able to filter the size to avoid packing super large files, with a list of skipped files included in the backup logs?

---
*AI Disclosure: Used Claude to reorganize and draft sections of this document from design discussion.*
