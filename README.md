# PostNL parcels, a ContextSprite plugin

Where a PostNL parcel is, whether it was delivered or waits at a pickup
point, and the delivery window if PostNL gives one, by its tracking code
and the postcode it goes to. It offers one tool, `track`, to the
assistants and workflows the person shares it with.

PostNL has no open service for this. The plugin reads PostNL's own track
and trace, the page anyone can open with a code and a postcode, and it
does so through the [Browser plugin](https://github.com/contextsprite/plugin-browser):
its manifest says `"uses": ["browser"]`, and the box sets the Browser up
with it. It reaches no server itself. It is for a person looking up their
own parcels, a few times a day at most.

The tracking code and the postcode go to PostNL. Names, addresses and
contact details in PostNL's answer are not passed on.

    cargo test          # reading what PostNL answers
    rustup target add wasm32-wasip2
    ./build.sh          # out/parcel-postnl.wasm, out/parcel-postnl.json

A plugin is a WebAssembly component plus a manifest. The box runs it in a
sandbox: it reaches only the servers and plugins its manifest names,
through the box. The interface it is built against is in `wit/host.wit`,
copied from [contextsprite/hub](https://github.com/contextsprite/hub).

A tag `vX.Y.Z` matching the manifest's version makes a release with both
files and their checksums. A box installs the release the hub's index pins.
