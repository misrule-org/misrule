<div align="center">
    <img src="./docs/MISRULE_github_readme.png" alt="Origami upside down crown with 'misrule' written on it" />
</div>

<h1 align="center">MISRULE</h1>

Misrule is a suite or ecosystem of live performance software, similar to what you may find in theatre, concerts, or television for example. We take a modular approach to design in order to enable the end user to choose their configuration, hardware, networking etc. since every show, event, and birthday party is different. This software is given freely under the AGPL-3.0-only OSS license so that everyone from the kid playing with a micro projector in his bedroom to the professional working in corporate events.

Our initial (current) focus is on producing a media server for projection and video design, but hope to continue to expand the ecosystem to support sound, lighting, automation, stage management, comms and more.

### The Currently Planned Ecosystem

| Name | Description |
| --- | --- |
| CHORUS | Audio output node for rendering/playing back audio. |
| DREAM | A visualizer application (potentially embedded in LOOM as well) for viewing the stage/world/systems/lighting pre viz |
| FABLE | Central show server which manages cues, media, communications, inputs, outputs, and synchronization |
| KILN | Media transcoding and preparation worker. |
| LANTERN | The render node for video/projections content. |
| LOOM | The programming interface or desk used to control FABLE and modify the show and its contents. |
| MARGIN | Note taking app which stores and distributes notes through FABLE to stakeholders like designers, directors, stage managers. Allows interactive note taking, sorting, commenting, with cue numbers and snapshots of show state when it's taken. |
| TELLTALE | Optional monitoring app that is used to start, restart, stop, configure, update, install MISRULE products with health checks. |

## This Repository

This repository has been set up as a `cargo workspace` hosting multiple rust crates and applications which all share dependencies and functionality. Any crates that are built to support the MISRULE ecosystem but can stand on their own and be useful to outside projects will be moved to their own repository like [`flick-time`](https://github.com/misrule-org/flick-time).

Within the `/docs` directory you will find things like: 

- [`Coding Standards`](./docs/coding_standards.md)
- [`AI Policy`](./docs/ai_policy.md)
