# Configuration Options

This is a quick catalog of configuration options that get written down every time I think "We will need a toggle for that!".

## Show Options

| Option | Values | Default |
| --- | --- | ---: |
| Cue time | `float` | `3.0` |
| 
### Encoding

| Option | Values | Default |
| --- | --- | ---: |
| Rendition Codec | `HAP` / `HAPQ` | `HAP` |
| Proxy Codec | `H.264` / `H.265` / `AV1` | `H.264` |
| Rendition Max Size | `pixel` | 3048 |
| Proxy Max Size | `pixel` | 1280 |
| Image Max Size | `pixel` | 2048 |
| Watch Folders | { `machine`,`path` } | `$USER_FOLDER/MISRULE/watch/` |

### Media Storage & Transfer

| Options | Values | Default |
| --- | --- | ---: |
| Transfer mode | `user` / `background` / `full` | `user` |
| Redundant source backup locations | { `machine`, `path` } / `None` | `None` |
| Cache location | { `machine`,`path` } | `.local/cache/` |
| KILN source store location | `path` | `.local/store/` |

### Show File

| Option | Values | Default |
| --- | --- | ---: |
| Autosave | `true` / `false` | `true` |
| Autosave Frequency | `minutes` | `15` |
| Backup on save | `true` / `false` | `true` |
| Minimum time between backups | `minutes` | `30` |
| Maximum backups | `number` | `50` |
| Export with media | `true` / `false` | `true` |
| Export with media sources | `true` / `false` | `false` |
| Export with all media versions | `true` / `false` | `false` |
| Automatic `jj`/`git` commits | `true` / `false` | `true` |
| Save undo tree | `true` / `false` | `true` |
| Undo tree depth | `number` | `1000` |
