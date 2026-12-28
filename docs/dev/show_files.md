
# Show Files

General information about show files.

## IDs

Every object in a show possesses a unique identifier `[prefix]-[32bitHex]` producing id's such as `c-D5309FB4` for a cue. Internal representation of IDs are in new types which have the prefix associated with them so when they are seralized they print the pretty version. The 32 bit representation of the ID is `unique` for the show, which manages minting and assigning of ids.

| prefix | type |
| --- | --- |
|c  | Cue|
|cl | Cue List|
|cv | Curve|
|i | Input|
|md | Media|
|mp | Mapping|
|ot | Output|
|so  | Scene Object|

> [!NOTE]
> While prefixes are not technically necessary as every u32 ID is unique, these allow for storing of ids in the json show file format in areas which may have mixed ID sets or enums which hold IDs of different types, such as Media or Sound or Light.

ID's are generate on creation and compared against existing IDs with any conflicts rerolled until a clean ID is generated per type. Non file ids are just the `u32` representation of the hex.

```json
{
    "active-cuelist": [
        "cl-01020304",
    ],
    "linked-cuelists": [
        [
            {
                "main": "cl-01020304", "linked": ["cl-12345678","cl-A8E7C6F3"]
            }
        ]
    ]
}
```

Owned objects are stored within the file as the whole nested object (cue in a cuelist) where shared objects (media, input) are stored in the file by id.
## Show Files

The show exists as multiple files in a folder, spreading out the data and accessibility of files. The folder format represents an abstract shape of the shows elements.

1. Every file is human-readable and editable JSON.
2. Manual edits may break the show, but the access increases chances of fixing a corrupt files.
3. Load checks should resolve most issues like conflicting IDs to the best of the systems capabilities.
4. Automatic git/jj commits track show history and progress, allowing for remote distribution and versioning.

Files within the show folder structure decide what exists, and IDs are take from the internal ID in the file, not file name. File names are helpful visual references for humans walking the tree. There is no maintained manifest of everything in the show, missing items are identified by ids which reference something that does not exist

|Item| N:File |Container| Max |
| --- | :---: | --- | :---: |
| Show | 1:1 | `root` | 1 |
| CueList | 1:1 | File | N |
| Cue | N:1 | CueList | N |
| Curve | N:1 | File | 1 |
| Media | 1:1 | Dir/Files | N |
| Animation | N:1 | File | 1 |


**Example Show Folder**

```
MyShow/
    .backups/
        v0001_2026-12-28_08-20/
        v0002_2026_12-28_08-59/
    .local/
        undo.json
        crash.log
        go.json
    show.json
    cuelists/
        BC01FF99.json
    objects/
        A5C9F1ED.json -- One SceneObject per file
    media/
        AF84C4B8/
            media.json      -- Points to the media file & history with attributes
            my_move.mov     -- Actual media file.
            history/        -- Holds previous versions which have been replaced.
                FF00CC00.mov
                FFBBCCDD.mov
        3003532D/
            media.json
            castle_with_long_name.fbx -- No other versions so no history.
    curves.json
    animations.json
    outputs.json
    inputs.json
    devices.json
```

> [!NOTE]
> The ID in the filename may be unnecessary as the ID will be stored within the file. It is nice for uniqueness but the additional padding may be unhelpful for path names on windows which are already constrained. The primary reason for using the name of the object/cuelist/media etc. is user readability and accessibility. From a purely technical standpoint it would make more sense to just name the files by their ID and be done with it as IDs are unique to the show. Users would not typically be rooting around in the raw files, but if something needed to be looked at or manually tweaked for a fix the names are helpful.


### Saving and Recovery

A bad write must leave either the old file or the new one, never half of one.

* [ ] **Atomic Saves**: Each changed file is written to a temp file, synced then renamed over the original.
* [ ] **Crash Journal** Edits since the last save are appended to a journal in `./local` it is cleared only after every changed file is written and synced.
* [ ] **Cross-file consistency**: A save can touch multiple files. Operations store final values, so replaying the journal over a half-finished save is harmless.
* [ ] Undo Tree - Held in memory and optionally saved in `.local/`. If it cannot be read, undo is lost and show is not.

### Loading

Loader will read in all files, then resolve conflicts. All conflicts are reported, do not stop at the first.

* [ ] Loader checks every reference and reports what it cannot resolve.
* [ ] ID conflicts:
    * [ ] Current Slice: reported and file is refused.
    * [ ] Future: Diff/Merge tool to resolve conflicts.
* [ ] Never silently drops data.
* [ ] A torn last line in the journal is discarded

### Schema and Validation

Show files are stored in plaintext JSON and are validated against schemas for testing and validation at runtime. Schemas should be maintained and updated with any updates to the structs representing the saved data. Any breaking changes to the schema must increment the schema version.

Schema version is stored in the `ShowFormat` which contains valid schemas for that format. The show Format is an `u32` stored in the `show.json`, and the actual schema versions are in a `const SHOW_FORMAT` in the app. This allows us to bump a schema version for a specific filetype like `cuelist` without having to bump the version on all schemas.  
