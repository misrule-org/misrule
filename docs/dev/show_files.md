
# Show Files

General information about show files.

## IDs

Every object in Chimera possesses a unique identifier `[prefix]-[32bitHex]` producing id's such as `c-D5309FB4` for a cue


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


ID's are generate on creation and compared against existing IDs with any conflicts rerolled until a clean ID is generated per type. Non file ids are just the `u32` representation of the hex.

## Show Files

The show exists as multiple files in a folder, spreading out the data and accessibility of files. The folder format represents an abstract shape of the shows elements.

1. Every file is human-readable and editable JSON.
2. Manual edits may break the show, but the access increases chances of fixing a corrupt files.
3. Load checks should resolve most issues like conflicting IDs to the best of the systems capabilities.
4. Automatic git/jj commits track show history and progress, allowing for remote distribution and versioning.

**Example Show Folder**

```
MyShow/
    show.json
    cuelists/
        main.json
    objects/
        moon-box.A5H9P1KQ.json -- One SceneObject per file
    media/
        index.json
    curves.json
    animations.json
    outputs.json
    inputs.json
    devices.json
    .local/
        undo.json
        crash.log
        go.json
```

### Saving and Recovery

A bad write must leave either the old file or the new one, never half of one.

* [ ] **Atomic Saves**: Each changed file is written to a temp file, synced then renamed over the original.
* [ ] **Crash Journal** Edits since the last save are appended to a journal in `./local` it is cleared only after every changed file is written and synced.
* [ ] **Cross-file consistency**: A save can touch multiple files. Operations store final values, so replaying the journal over a half-finished save is harmless.
* [ ] Undo Tree - Held in memory and optionally saved in `.local/`. If it cannot be read, undo is lost and show is not.

### Loading

* [ ] Loader checks every reference and reports what it cannot resolve.
* [ ] Never silently drops data.
* [ ] Unknown fields are preserved on save, so a hand edit or newer file version is not destroyed.
* [ ] A torn last line in the journal is discarded

### Schema and Validation

Show files are stored in plaintext JSON and are validated against schemas located in the `Chimera/apps/mind/schema/` directory for testing and validation at runtime. Schemas should be maintained and updated with any updates to the structs representing the saved data. Any breaking changes to the schema must increment the schema version.
