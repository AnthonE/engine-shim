# engine-shim

An open native engine under s&box's open C# engine. s&box's engine layer is
MIT (github.com/Facepunch/sbox-public): the scene system, networking,
UI, hotloading, the compiler, the dedicated server. It runs on a closed
core, `engine2`, under the s&box EULA. A game only talks to the C#. This
repository reimplements the interface between them, in Rust, so the same
C# and the games built on it can run with no closed binary under them: on
our own servers, on Linux, and later in a browser.

This is research. Nothing here is a product yet.

## Where this stands: s&box of 29 December 2026

`SBOX_PUBLIC_COMMIT` moved 1,891 commits, from 28 October. In between, s&box
replaced Source 2's renderer with its own (Borealis: C#, Vulkan, Slang
shaders, MIT, in sbox-public), and took its sound mixing, its windows and
its Steam calls apart from the native engine or into C#. There is less under
it to stand in for: `igen_engine` has 3,153 slots (it had 3,578).

Works, on this library, with none of Facepunch's downloads:

- the dedicated server boots, loads Sweeper, hosts it (`status` says so)
- a headless player joins it, by its own identity and ticket, is sent the
  game's code, compiles it, and is in ("joined in 1.4s")
- physics: `tools/physdrop.sh`, `jointrig.sh` and `surfacerig.sh` measure
  what they did (below)
- **a player in a window, drawn by Borealis**, s&box's own renderer: Sweeper
  hosted by one process and played in another (`+shimwindow`), its cubes lit
  and shadowed, its text drawn, and the keys drive the cube through them.
  Seen on lavapipe under Xvfb only, no real GPU yet. What it draws is
  compiled here from s&box's open repository (`tools/client.sh`): its
  shaders, its materials, and those models that are only primitives
  (`tools/content`)
- **Grubs, from its own sources**: hosted, joined in a window and into a
  match, its menu's scene, its islands, its terrain (meshes it builds as it
  runs), its grubs and its HUD drawn, with nothing from sbox.game
  (`tools/grubs.sh`). See the shader held back for it, below
- **models of mesh files**: `tools/content` compiles FBX, OBJ and DMX, with
  their bones and skins, body groups, skins, attachments, painted blends and
  collision. Checked against 98 of Grubs' models as s&box compiled them (its
  package of May, from the sources of that day), 300 vertices a mesh and 60
  triangles a model: places, uvs, weights, skeletons, which way triangles
  face, masks and attachments agree on all 98 (a mesh in fifty vertices may
  miss one), and collision on all but four hulls, simplified another way.
  Normals were compared only where s&box left them uncompressed, on a few
- **animations** (`engine2/src/anim2/`): s&box's new animation graphs
  (AnimGraph 2) compiled, loaded and run, and so Grubs' grubs, drawn in a
  match, stand, crawl, fall, slump when hurt and hold and aim a bazooka.
  A graph is compiled by s&box's own compiler, out of its editor's source,
  on this library (`tools/graphs`); skeletons and clips from their FBX files
  by `tools/content`. All ten of Grubs' graphs, nine skeletons and 54 clips
  compile. See "AnimGraph 2", below, for what was checked and what isn't there
- **sound** (`engine2/src/sound.rs`): a player hears the game, and a
  microphone is heard and sent. s&box mixes in C#; the sound card, the files,
  the decoders and voices' Opus are this library's. See "What a player hears"

Doesn't yet, or isn't known to:

- **our own renderer** (`render/`, and in `engine2` `camera.rs`, `window.rs`
  and `render/`) drew the scene native kept. Native keeps none now, so it
  doesn't build against this s&box; the `render` feature is off by default.
  What it did is in the sections below, and builds at 7336e94
- **what `tools/content` leaves out**: a model's own old-style animations
  (the sequences in a `.vmdl`), a clip's events, root motion and loop
  smoothing, hitboxes, jiggle bones, game data, an FBX's vertex colours, a sky's
  cubemap, and levels of detail s&box would simplify (the whole mesh is drawn
  at every one). Each model says what it's without
- **s&box's own models and images**: its repository names 5,185 mesh files and
  has one, and has next to no images, so the engine's and Citizen's models
  aren't drawn, and their materials are plain colours (a grub's skin)
- **a panel with a CSS filter** crashes lavapipe: `ui_filter` drawn with
  `ui_cssbox_batched` reads through an empty descriptor in Mesa 25.2.8's
  code. It does with s&box's own compiled models too, and without the game's
  shaders. Whether a real GPU minds isn't known. Grubs was seen with
  `game/core/shaders/ui/ui_filter.shader_c` moved away, its filtered panels
  missing or drawn over others
- **the rest of AnimGraph 2** (below): aim IK, warps, events in clips that a
  graph asks about, morphs, and recording
- **Sandbox** (`SANDBOX_COMMIT`, `tools/fullgame.sh`), the Windows build and `tools/build.sh`'s packages
  haven't been tried on it
- **a game's code isn't sandboxed.** s&box now sandboxes games with its own
  build of .NET, which its download brings; on Microsoft's, which this uses,
  a game's C# can do what the process can (the server says so as it loads
  one). Host and join only what you trust
- players and servers on Facepunch's own builds: never tried. Both ends say
  their network protocol (1136 here) and refuse another

The sections from "What runs now" on were written and measured on the s&box
before, except where they say otherwise.

## How the two halves meet

Measured on sbox-public at the commit in `SBOX_PUBLIC_COMMIT`:

- The launcher is plain .NET. It loads `bin/<platform>/libengine2.so` with
  `NativeLibrary` and calls one export, `igen_engine(hash, managed, native,
  structSizes)`. Native fills `native` with a function pointer per slot and
  keeps `managed`, the callbacks it may call back into.
- The table is written by Facepunch's own generator (`engine/Tools/InteropGen`,
  MIT) from the `.def` files in `engine/Definitions` (MIT). The same
  generator writes the C++ side, so the slot order is exact.
- The runtime table, `igen_engine`, has 3,153 slots: functions, field
  accessors and the casts between classes, plus 75 managed callbacks the
  other way. The editor is a separate table, `igen_tools`,
  with 4,773 slots (the Qt layer the editor's C# draws with). Hammer,
  ModelDoc and AnimGraph's editors add 642, 31 and 3. A game or a server
  needs only `igen_engine`.
- Steam is behind the same table (`SteamNative`: networking, lobbies,
  identity, the Workshop).
- Besides `engine2`, the managed side loads SDL3 for its windows and input,
  and a client meshoptimizer, all open; and `sdl_support`, which isn't in
  sbox-public (`engine2/src/sdl_support.rs` answers for it).
- A string or an array comes back by value (`InteropData`: a pointer, a
  length, and whether managed is to free it). Ours are lent. `gen/` turns a
  function here that returns a C string's pointer into one.

## What runs now

Facepunch's managed dedicated server (`engine/Launcher/SboxServer`) builds
on Linux from the public repo and NuGet alone. On `libengine2.so` from this
repository it boots as a dedicated server, compiles and loads a game, and
runs it:

```
engine-shim: dedicated=True editor=False headless=True
Loading game 'local.sweeper#local'
game.load success local.sweeper#local 2581ms [... assemblies=60, resources=154, fonts=12, scene=454]
```

That is Facepunch's Sweeper sample: its C# compiled in the engine, its
scene loaded, its components started. 131 of the 3,578 slots are called on
the way; 33 are written by hand (`engine2/src/impls.rs`), among them a null
audio device, the empty render device Facepunch's engine already runs a
server on (`RENDER_DEVICE_API_EMPTY`), and compiled resources read as
plain JSON. Every other slot is a generated stub that records its first
call and returns zeroes, or a fresh zeroed block where it returns a pointer.

Native objects of the handle classes (scene objects, worlds, lights,
physics bodies) are made and registered: every `Create…` slot that returns
a handle calls managed's `HandleIndex.RegisterHandle(pointer, type)` with
StringToken's type token (`engine2/src/handles.rs`), so the physics world
and the colliders now exist. Casts between classes return the same object.

The way in for players is written. A dedicated server logs on to Steam
before it opens its sockets; here logging on succeeds without Steam
(`ISteamGameServer_LogOn…`, answered with the `SteamServersConnected`
callback). The server then listens with Facepunch's own networking code
over our transport (`engine2/src/net.rs`): the 29 `Glue.Networking` slots,
which hold the listen sockets, connections, poll groups and messages in the
layout managed reads, carried over QUIC through WebTransport on the
server's port (27015/udp), as Gates' shards speak it. Reliable messages
ride one stream in order; the rest go as datagrams, dropped rather than
waited for. A browser can reach the same port one day.

Players are who they prove they are (`engine2/src/steam.rs`). The server
welcomes each connection with a fresh nonce; the player's Elo Pros
launcher signs it in with Ethereum (`prove`, EIP-4361, over the address
they dialled), and that proof is the ticket managed hands
`BeginAuthSession`. The server recovers the signer (`engine2/src/siwe.rs`:
keccak and secp256k1, no network call), checks the domain, the nonce (once)
and its age, and answers `ValidateAuthTicketResponse` as Steam would. A
player's id is their address's first 8 bytes, where Steam has a SteamID.
With no launcher a player has a guest ticket.

| | |
| --- | --- |
| `ENGINE2_SIWE_DOMAINS` | the names a server answers to (commas). Set: only a sign-in for one of them gets in. Unset: a development server, which takes guests at their word |
| `ENGINE2_TLS_CERT`, `ENGINE2_TLS_KEY` | the server's certificate (PEM). Unset: a self-signed one, its hash printed at start (valid 14 days, WebTransport's rule) |
| `ENGINE2_CERT_HASH` | a player pins a self-signed server by that hash. Without it a player checks the system's roots, and takes any certificate on loopback only: the sign-in has no channel binding, so an unchecked relay could sign in as the player |
| `ENGINE2_ELO_GAME` | the title's slug in the Elo Pros catalog: what the launcher signs for, and what copies are checked against (default `engine-shim`) |
| `ENGINE2_IDENTITY` | an id to be, over the launcher's |

A server is on the store the way Gates' shards are (`engine2/src/elo.rs`,
after elo-pros-launcher's `ROOMS-SERVER.md` §4). The name, map and cap
managed hands Steam's game server become a shard-list row
(`elo-shardlist-v1`), a status endpoint answers the launcher's count, and
on a title that sells copies a signed-in player's wallet is asked about at
join and the roster every two minutes: a definite "no copy" refuses or
kicks (the player hears why), and "could not look" never does.

| | |
| --- | --- |
| `ENGINE2_PUBLIC_ADDR` | `host:port` players reach this server at: the row's `addr`, and the `elo://join/<slug>/<addr>` link printed at start |
| `ENGINE2_SHARDLIST` | where to write the row, kept current; the origin serves `$SCRY_DEPOTS_DIR/<slug>/servers.json` as written |
| `ENGINE2_SHARD_ID` | the row's `id` (default: the address) |
| `ENGINE2_STATUS_ADDR` | where `GET /status.json` answers, plain HTTP (`{"players":…,"max_players":…,"tick":…}`), and beside it `GET /online.json`, who is signed in and since when: the store's playtime and friends' "playing now" read it |
| `ENGINE2_STATUS_URL` | where the world reaches it, for the row's `status_url` (https, behind your proxy) |
| `ENGINE2_ELO_ORIGIN` | `https://elopros.com` arms the copy check (`/api/ticket/<slug>/…`). Unset: nothing is checked |

Measured under the real server (Sweeper, hosted with `+shimhost`): it logs
on, prints `Server started!`, listens on QUIC, and writes its shard row
from what managed set (`"Sweeper Dedicated Server"`, map `Sweeper`, 64
players). A player dialling in (`net.rs`'s `probe`, below) is accepted by
managed's own `ShouldAcceptConnection`, welcomed with a nonce, counted in
`status.json`, and sent s&box's first handshake message, the server's info,
compressed with LZ4 (the eight `LZ4Glue` slots, `lz4_flex` behind them).

**And a player joins.** The same launcher runs as a headless s&box player
(`+shimclient <address>`), on this library too, and joins with s&box's own
`connect`: the handshake, the game's code sent over the network (Sweeper
is a local project), the scene's snapshot. With a launcher signing in
(here the stand-in below) and a server that takes only a sign-in for its
address, the player is their wallet's id, the server checks the proof,
says `[17865156273432703638] is connected`, and `online.json` names the
wallet. The scene comes up on both sides with no error: every component
enables (the object state below).

```sh
# a stand-in launcher (test key 9), a server that wants sign-ins, a player
ELO_LAUNCHER_SOCKET=/tmp/l.sock cargo test --release -- --ignored stand_in_launcher &
ENGINE2_SIWE_DOMAINS=127.0.0.1:27015 ENGINE2_STATUS_ADDR=127.0.0.1:27016 \
  SBOX=../sbox-public sh spike.sh 140 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj +shimhost &
# once "Server started!":
(cd ../sbox-public/game && ELO_LAUNCHER_SOCKET=/tmp/l.sock ./sbox-server +shimclient 127.0.0.1:27015 +instanceid 2)
curl -s 127.0.0.1:27016/online.json
```

```sh
ENGINE2_PUBLIC_ADDR=127.0.0.1:27015 ENGINE2_STATUS_ADDR=127.0.0.1:27016 \
  SBOX=../sbox-public sh spike.sh 90 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj +shimhost
# once it says "Server started!":
curl -s 127.0.0.1:27016/status.json
(cd engine2 && ENGINE2_PROBE=127.0.0.1:27015 cargo test --release -- --ignored probe --nocapture)
```

Players can also reach a server by its identity rather than its address,
through the relay (`engine2/src/relay.rs`, the `relay` binary): a server
behind a NAT, or one hiding its address, registers there, and s&box's own
`ConnectToSteamId` finds it. A server proves its identity with its host
key, so nobody can register as someone else's server; the relay pipes each
player's stream to the server untouched, so the handshake, the nonce and
the sign-in run end to end, and it reads none of it. Measured: the real
server, registered through the relay with a host key it made, takes the
probe dialling it by identity, and sends the same first message.

| | |
| --- | --- |
| `ENGINE2_RELAY` | `host:port` of a relay. A server registers its identity socket there; a player's `ConnectToSteamId` goes through it |
| `ENGINE2_HOST_KEY` | a server's key file (64 hex digits, made on first start, 0600): its identity across restarts, proven to the relay |
| `ENGINE2_RELAY_PORT` | the `relay` binary's port (default 27080, udp); its certificate is a server's (`ENGINE2_TLS_CERT`/`KEY`, or self-signed and pinned) |
| `ENGINE2_RELAY_METER`, `ENGINE2_RELAY_SECRET` | the relay asks the Elo Pros meter (`https://elopros.com/api`, scry-forge's `meter/gamerelay.py`) whether a server may register, and beats each minute with its players: billed by the player-hour from its developer's credits, and dropped when they run out. Unset: every server carried free, a relay for your own |

A developer puts a server on their bill with `relay claim <host key file>
<account>`: its address and its host key's signature over the claim, for
the dev console. Measured against scry-forge's own meter, served alone:
the claim lands, the server registers through the relay, a player joins it
by identity with s&box's `connect <identity>`, and the first beat lands one
ledger line (`gamerelay:<session>:0`, 1¢ for ten minutes).

```sh
cargo build --release && ENGINE2_RELAY_PORT=27080 ./target/release/relay &
ENGINE2_RELAY=127.0.0.1:27080 ENGINE2_HOST_KEY=$PWD/host.key \
  SBOX=../sbox-public sh spike.sh 90 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj +shimhost
# its identity is the SteamID "Server started!" prints:
(cd engine2 && ENGINE2_PROBE=127.0.0.1:27080 ENGINE2_PROBE_ID=<identity> cargo test --release -- --ignored probe --nocapture)
```

A sign-in through a relay names the relay's address, so a server behind
one lists the relay's name in `ENGINE2_SIWE_DOMAINS`.

**A player finds a server** (`engine2/src/serverlist.rs`). s&box's server
browser, `CServerList` (what `Networking.QueryLobbies`, `JoinBestLobby` and
the `servers` command ask), is answered from shard lists rather than
Steam's master servers. A server's row carries, past the store's fields,
what the browser shows and filters on: its `identity`, its `game`, the
`tags` managed sets (`protocol`, `gameident`, `mapident`, `hdn`...) and
`password` when it has one. A player reads the lists, keeps the rows
that pass managed's filters (Steam's `gametagsand`, `gametagsnor`, `map`),
asks each one's `status_url` for its players and takes the time that took as its
ping, and hands each to managed as Steam's `gameserveritem_t`. A server's
identity, once listed, is where `connect <identity>` goes: straight to its
address, no relay between. With no Steam client, managed's lobby query
comes back empty and the server list is the whole answer.

| | |
| --- | --- |
| `ENGINE2_SERVER_LIST` | where a player looks for servers: files, or `http(s)://` URLs of `elo-shardlist-v1` documents (commas between) |

Measured: the real server, hosting Sweeper, writes its row (`"tags":
"revision:,protocol:1113,gameident:local.sweeper,..."`, its identity
`76561201477069945`); a headless player reading that list runs `servers`
and gets `127.0.0.1:27015 SteamId=76561201477069945 Game=Sweeper
Map=Sweeper Players=0 MaxPlayers=64 Ping=1`, then `connect
76561201477069945`, which dials the row's address. The server says `is
connected` and the player loads the game.

```sh
ENGINE2_PUBLIC_ADDR=127.0.0.1:27015 ENGINE2_SHARDLIST=/tmp/servers.json \
  ENGINE2_STATUS_ADDR=127.0.0.1:27016 ENGINE2_STATUS_URL=http://127.0.0.1:27016/status.json \
  SBOX=../sbox-public sh spike.sh 240 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj +shimhost &
# once "Server started! (SteamID: <identity>)":
(cd ../sbox-public/game && ENGINE2_SERVER_LIST=/tmp/servers.json ./sbox-server +shimclient <identity> +shimrun servers +instanceid 2)
```

The rest is tested the way managed calls it (`cargo test`): a proof a
stand-in launcher signed, a player without a copy refused at the door by a
stand-in origin, a kicked one hearing why.

Native objects remember (`engine2/src/state.rs`, `handles.rs`), and gen/
writes all of it from the managed interop:

- **What they were made with.** Every create that hands managed a handle
  registers the object as its class (a light, a body, a shape, a joint;
  the `Add…` slots of a physics world and body too), and keeps its pointer
  arguments. A getter that answers with another object's handle (`GetWorld`,
  `GetBody`, `GetParent`) gives the one of that type it was made with.
- **What each `Set…` stored, for its `Get…`.** A setter and a getter of
  the same name and value type (passed by value or by pointer to a struct,
  returned by value or through an out pointer), and every field accessor
  pair: 798 slots, 339 properties. A raw pointer is never kept (a string,
  a buffer: managed's, gone after the call).

Measured: Sweeper's scene loads on the server, and on a player who joins
it, with no error at all, and the physics world steps on both.

**Things move** (`engine2/src/physics.rs`). Where s&box's native engine
runs Box3D, worlds, bodies and shapes here are Rapier's (MIT/Apache-2.0,
pure Rust, so the browser too), in s&box's units (inches, kilograms;
Rapier's tolerances told so). 268 slots are written, the physics ones and
the result vectors they fill:

- **Bodies**: static, keyframed (sent to a target each step) and dynamic;
  position, rotation, velocities, impulses and forces (spent each step, as
  Box3D's are), damping, gravity and its scale, motion locks, sleep, CCD.
  Mass comes from the shapes at their surfaces' densities, unless managed
  sets a mass, a centre or an inertia over it; mass updates defer while a
  collider builds its shapes.
- **Shapes**: spheres, capsules, boxes, hulls, triangle meshes and height
  fields, each with its tags, its surface, friction, elasticity, and
  whether it is a trigger, ignores traces or weighs nothing.
- **Surfaces** (`engine2/src/surfaces.rs`): each `.surface` the game
  loads (`Sandbox.Surface`: core's wood, metal, rubber... and a project's
  own) is added by name and given its friction, elasticity and density;
  managed keeps the index it gets. A shape is made of one (by index or by
  name; none named is the default, `surfaces/default.surface`'s 0.8, 0.05
  and 2,000 kg/m³) and takes its friction and elasticity unless managed
  sets its own, and weighs its volume at its density. Two shapes touching
  mix as Box3D's do: friction the geometric mean, elasticity the greater.
  A mesh's or height field's triangles can each be of their own surface
  (a model's collision mesh, a terrain's painted materials): a contact
  takes the touching triangle's friction and elasticity, and a trace or a
  touch reports its surface. Nothing bounces off a contact slower than
  its surfaces' bounce threshold (Box3D's restitution threshold), so
  things come to rest. A surface reloaded reaches the shapes made of it,
  and their mass. A model file's shapes name their surfaces by hash,
  found by name when managed asks.
- **The step**: `StepSimulation` steps, then tells managed each body that
  moved (`PhysicsEngine.OnActive`: where, how fast, whether it fell
  asleep), which is how a `Rigidbody` follows its body.
  `ProcessIntersections` hands over touches begun, kept and ended and
  triggers entered and left, in managed's notification layout, each
  shape's collision mask deciding what it hears.
- **Collision rules**: the project's `CollisionRules` (the JSON managed
  sends) decide per pair of tag sets whether two shapes collide, trigger
  or ignore each other, by managed's own rule (the least colliding pair,
  else the tags' defaults, else collide).
- **Traces**: rays, and spheres, boxes, capsules, cylinders and cones
  swept, or a body's own shapes; the nearest hit or all of them, through
  managed's tag filters (require, any, exclude), its trigger and object-set
  masks and its filter delegate, with the hit's body, shape, surface, tags
  and triangle. Also traces against one given shape, and `FindInPhysics`'s
  sphere, box and frustum queries.
- **Joints** (`engine2/src/physics/joints.rs`): all nine of s&box's kinds,
  each one of Rapier's generic joints, on Box3D's axes (a hinge turns
  about its frame's z, a slider and a wheel's suspension run along its x):
  welds (rigid, or soft on their springs), springs and ropes (a range, a
  rest length, pulling or pushing only), hinges and sliders with limits,
  springs, motors and friction, ball joints with twist and swing limits,
  a target rotation or a motor, wheels (suspension, steering, a spinning
  motor), motor (control) joints, upright joints and filter joints. A
  joint pulled past its strength is told to managed once
  (`PhysicsEngine.OnPhysicsJointBreak`); a body removed takes its joints.
- **Handles**: bodies, shapes and joints removed free their managed
  handles, so managed's objects stop being valid with them.

Measured under the real server: Sweeper's scene has 72 physics cubes
stacked on a plane. With `tools/physdrop.sh`'s watcher in it, all 72 start
awake, settle (the lowest at z 14, half a cube) and are asleep within two
seconds; managed hears 150 collisions begin; a trace down from above hits
the top cube, its normal up; a cube kicked up at six seconds (managed's
`ApplyImpulse`) wakes 30 of them and they settle and sleep again. No error
on the server, nor on a player who joins it (whose own world steps,
traces and queries too).

```sh
sh tools/physdrop.sh ../sbox-public /tmp/physdrop
SBOX=../sbox-public sh spike.sh 25 +shimgame /tmp/physdrop/.sbproj
grep watch target/spike/server.log
```

And joints, by s&box's own joint components (`tools/jointrig.sh`): a
pendulum on a `HingeJoint` keeps to 100.0 from its pivot and to its plane
(y 0.00) as it swings from side to side; a chain of three `BallJoint`s
keeps its links 49.5 apart as it swings; a box on a `SpringJoint` (rest
100, 2 Hz) settles at 105.4, the 5.4 gravity's pull at that stiffness
predicts; a box on a vertical `SliderJoint` drops to its limit, -100,
and no way else; a `FixedJoint` with a break force of 1 breaks at once,
`OnBreak` fires, and its box falls to the floor.

```sh
sh tools/jointrig.sh ../sbox-public /tmp/jointrig
SBOX=../sbox-public sh spike.sh 12 +shimgame /tmp/jointrig/.sbproj
grep jointrig target/spike/server.log
```

Also tested the way managed calls it (`cargo test`): a ball dropped
through the slots alone falls, lands, is heard moving and falling asleep,
touches the floor, is traced, queried, filtered past, knocked back up and
removed. And surfaces: a ball of elasticity 0.9 dropped 182 comes back up
over 100 while the default's barely leaves the floor; a box pushed at 300
slides over 400 on ice (friction 0.01) and under 100 on the default; a
box of wood weighs 540 kg/m³ and twice that once the surface reloads; a
floor mesh half glue and half ice holds one box and lets the other slide,
traces and touches naming each half's surface; a height field's painted
cell traces as its own; a rubber ball set down gently doesn't bounce.

Measured under the real server with core's surfaces compiled (`sh
tools/compile.sh <sbox-public>/game/core surface`) and `tools/surfacerig.sh`'s
rig, made of s&box's own colliders on a floor of the default surface:

| | measured | predicted |
| --- | --- | --- |
| a ball dropped 180: default (0.05), rubber (0.4), metal sheet (0.25) | 0.2, 28.2, 10.8 | 0.45, 28.8, 11.25 (e²h) |
| a box pushed at 300: default, slippy_wheels, slippy_wheels with `Friction = 1` | 65.8, 591.5, 58.6 | 66.2, 592, 59.2 (v²/2μg, μ the geometric mean) |
| a 20 cube's `Rigidbody.Mass`: default, wood, metal, fabric | 262.2, 183.5, 354.0, 22.3 | the same (volume × density) |

and a trace down onto each box names its surface. In Sandbox's zoo the
props' model files name theirs: the office chair is rubber, plastic,
metal, fabric and slippy_wheels; the car seat fabric and metal sheet. All
18 bodies are asleep within two seconds, a player joins and stands, and
the cubes and joints above measure as they did.

```sh
sh tools/compile.sh ../sbox-public/game/core surface
sh tools/surfacerig.sh ../sbox-public /tmp/surfacerig
SBOX=../sbox-public sh spike.sh 20 +shimgame /tmp/surfacerig/.sbproj
grep surfacerig target/spike/server.log
```

## A real game: Facepunch's Sandbox

[Facepunch/sandbox](https://github.com/Facepunch/sandbox) (MIT), s&box's
Garry's Mod: 379 C# files, 151 prefabs, its own resource types. Its code
compiles in the engine, its resources (all JSON but its models and
materials) load, it hosts, and a player joins it.

Its map (`facepunch.flatgrass`) and some of its content
(`facepunch.sbox_content`, graffiti) are packages on sbox.game under
Facepunch's terms, not in the repository, and aren't fetched here. So
`tools/sandbox.sh` starts its dedicated server in one of its own scenes,
`zoo.scene` (a test level of editor meshes, props, a jointed car), and
adds a watcher. Measured (`grep shimwatch target/spike/server.log`):

- The level's 11 editor meshes have collision. Their collision is built
  at runtime by managed's `ModelBuilder` through the native model builder
  (`engine2/src/models.rs`: models, their bodies' descriptions, hulls,
  meshes and the physics container managed reads them back from, and the
  polygon triangulation the editor mesh is made with).
- All 18 of its bodies come to rest on them and sleep within two
  seconds: the car (a hull on four hinged wheels), and props whose
  collision is their model file's (`ModelCollider`, below).
- A player joins, spawns, and stands on the floor (`on Block`): the
  player controller's ground traces run on this library's physics.

```sh
sh tools/compile.sh ../sbox-public/game/core surface prefab sound decal
git clone https://github.com/Facepunch/sandbox ../sandbox
git -C ../sandbox checkout "$(cat SANDBOX_COMMIT)"   # Sandbox as of the engine's commit: its newest no longer compiles on it
sh tools/sandbox.sh ../sandbox
SBOX=../sbox-public sh spike.sh 120 +shimgame $PWD/../sandbox/sandbox.sbproj +shimhost
# once "Server started!" (startup waits a while on sbox.game for what it can't have):
(cd ../sbox-public/game && ./sbox-server +shimclient 127.0.0.1:27015 +instanceid 2)
grep shimwatch target/spike/server.log
```

All of the above in one step, the server and a player rendering frames
of flatgrass: `sh tools/fullgame.sh [seconds]`.

**The size of a server, measured.** The server and a player together call
540 distinct slots: 244 written by hand, 106 generated (handles and
remembered properties), 190 still stubs, most of them rendering, the
scene's render objects, Steam's bookkeeping and sound.

**Model files** (`engine2/src/assets/`, `fs.rs`). A model is a compiled
Source 2 resource (`.vmdl_c`): a container of blocks, most of them binary
KeyValues 3. Both are read here as ValveResourceFormat (MIT) reads them
(KV3 versions 1 to 5, uncompressed or LZ4). A model's collision is its
`PHYS` block (or the `.vphys_c` its `DATA` names): parts of spheres,
capsules, hulls and triangle meshes, with their masses and the bones they
follow, made into the same objects a model built at runtime is, so
`ModelCollider`, `ModelPhysics` and `Prop` take shapes from it as from
any. The engine's file system finds the file: managed links each file it
knows (a project's, one it downloaded) and names its project folders.
Measured: all 12 of the zoo's model colliders have their collision (a
washing machine of 80 kg among them), and their props rest.

The models it reads are the ones s&box itself downloads from sbox.game
into its cache (`game/download`): Facepunch's and creators' content,
under their terms, read where it lies and never copied into this
repository. The engine's own core models (`models/dev/box.vmdl`...) and
the player's (Citizen) come only with Facepunch's closed download, and
aren't read. `cargo test` checks a downloaded model when
`ENGINE2_SAMPLE_ASSETS=<sbox-public>/game/download/assets` names a cache.

**The rest of a model** (`engine2/src/assets/model.rs`, `anim.rs`): its
skeleton (bones, their parents, their bind pose in their parent's space
and the model's), its meshes (embedded in the model or `.vmesh_c` files
of their own: their bounds, draw calls, LODs and the mesh groups that
make its body groups), the hitbox sets and attachments its meshes carry,
and its sequences and animations, decoded from the model's ANIM, AGRP and
ASEQ blocks (ValveResourceFormat's segment decoders: full, static, delta
and compressed positions, rotations and scales). That is the 70 `CModel_*`,
`CHitBox*` and `CAttachment` slots a game reads a model through, so
`Model.Bones`, `Model.HitboxSet`, `Model.Attachments` and body groups read
as the file says. Every model in the cache reads (185: 656 meshes, 1,227
bones, 1,409 playable sequences).

**A model's key values** (`engine2/src/assets/kv3text.rs`): what its
author set on it, kept as KV3 text in the model (`m_keyValueText`): its
`prop_data` (a prop's health, whether it explodes and how hard) and its
`break_list` (the gibs it breaks into). Read into KV3 values, handed to
managed by name (`FindModelSubKey`) and written as the JSON it
deserializes them from (`KeyValues3ToJson`). All 52 cached models that
have any read (38 with `prop_data`, 87 break pieces). Measured in the zoo:
the TV has 15 health and six gibs, the explosive oil drum 100 and four;
killed, the TV is gone and its six gibs fall and sleep within three
seconds. Set off, the oil drum breaks into its gibs and spawns core's
explosion (`prefabs/engine/explosion_med.prefab`: compile core's
prefabs, sounds and decals too), whose `RadiusDamage` finds its
neighbours, traces its line of sight to each and pushes them for one
step: on the next, an unshadowed gib of 1 kg 128 away goes 11,916 in/s,
the 11,945 its force predicts (1e10/(d²+1) × dt / m); a body behind
another doesn't move.

And a model in the scene has a pose (`engine2/src/animation.rs`, the
`CSceneAnimatableObject` slots `SceneModel` drives): its bones in parent
space, as its animation graph leaves them (below), or the sequence
playing (a SkinnedModelRenderer's `Sequence`, played straight, looping or
not, at its rate, when it doesn't use its graph), or in bind pose,
with the renderer's procedural bones over them; carried to the model's
space, where a ragdoll's physics bones win; and placed in the world by the
object's transform. Bone merge too (clothing takes its body's pose). A
model's bones in the world are what `ModelHitboxes` places its hitboxes
on, in the hitbox system's own physics world, which `UseHitboxes()`
traces. Before this every scene model fell back to the (absent) error
model, which has no meshes.

Measured under the real server (`grep shimwatch target/spike/server.log`,
the watcher `tools/sandbox.sh` adds): the first-person arms s&box
downloads (70 bones, 48 capsule hitboxes, 114 animations) placed in the
zoo with a `SkinnedModelRenderer` and `ModelHitboxes`. A trace at a bone
hits that bone's hitbox (`hit hand_R on shimtarget ... after 198.9`) and
one 300 above it misses; turned a quarter and moved, the hitboxes follow
(the same shot at the left arm now hits the right one, in front of it);
playing `Punching_Right_Hit_01` (0.83s, looping), the hand swings out
from where it rested (9 from its graph's pose, 24 to 30 from its bind
pose), and a shot where it is hits `hand_R`. A player joins and stands as
before.

**Animation graphs** (`engine2/src/animgraph.rs`), s&box's first kind. A model's graph (the
`.vanmgrph` its key values name, or one managed sets) is read from its
KV3, the editor's own graph: its parameters, which managed lists and sets
(`AnimVariant`s, a trigger resetting itself once seen), and its nodes,
run each step from the root down, each once however many take it:
sequences and single frames, 1D and 2D blends with their inputs damped,
adds and subtracts (the additive layers a `_delta` sequence feeds), bone
masks (the model's weight lists, a bone not named taking its parent's),
weighted random choices, selectors by bool, enum or int, state machines
(states, transitions on parameter, time, finished, cycle and tag
conditions, blended over their duration, resetting what they say), speed
scale and cycle control. IK, look-at and foot locks pass their input
through. Measured on the arms' own punching graph (`cargo test`, from the
download cache): set `b_attack` and it resets itself, a punch the graph
chooses plays (`Punching_Left_Miss_02`, `Punching_Right_Miss_01`, ...),
the hand it's for swings out furthest, and both come back to rest. Under
the real server (the watcher, from tick 40): managed finds the graph (73
parameters), sets a weapon's speeds and `b_attack` through the shim, and
each attack swings a hand 9 to 11 out, left or right as the graph picks.

**AnimGraph 2** (`engine2/src/anim2/`), s&box's animation graphs since: a
skeleton (`.skel`), clips made on it (`.anim`) and a graph of nodes (`.ag`),
none of them the model's. Written from what s&box publishes: its
`GraphBuilder` and editor nodes, which say what each setting does, and its
tests, which say what comes out. Its native code for it isn't open, so where
neither says, this does what seemed right. `def.rs` reads a compiled graph and
refuses one that makes no sense; `run.rs` runs it: values, clips, 1D, 2D and
speed blends kept in step by sync events (`track.rs`), selectors, state
machines (transitions within transitions, matched in time or in step, forced),
layers and masks, look-at, two-bone and foot IK (`ik.rs`), graphs within
graphs, triggers and tags. `builder.rs` is the native half of `GraphBuilder`,
`SkeletonBuilder` and `ClipBuilder`: 759 slots `gen/` routes to it by the
names in s&box's definitions.

Checked:

- s&box's own tests of it, ported and passing on a skeleton made here
  (theirs want Citizen): transitions from the frame they're taken on, a blend
  in step that's over before its source starts again, clips played backwards,
  what a hand reaches with an offset on its target, where a head looks, nine
  ways, and what a damaged clip must not read
- the clips Grubs' grub plays, against the same clips as s&box compiled them
  (its package of May, sources of that day; `clips_are_as_the_engine_compiled_them`):
  of 39, 36 have every bone within 0.05 units and half a degree in every
  frame, one is 1.2 degrees off in one frame, and two weren't the same kind
  then (added now, whole before)
- Grubs' graphs under inputs put to them at random for 20 s each: the grub's
  630 nodes take some 25 us an update, and each input plays the clip its name
  says (falling `mid_air`, sliding `damage_slide`). Whether s&box blends to the
  very same pose isn't known: nobody has run both
- in a match, six grubs before a player's camera, each held in a state. A
  grub driven by keys wasn't seen moving: drawn in software, a frame of
  Grubs takes seconds

Not there: aim IK and warps pass their clip through, a chain isn't turned with
its two-bone target, clips have no foot, curve, ID or transition events for a
graph to ask about, high detail bones are always moved, and a resource is
found by its path only, not its GUID.

**Animation events and tags.** A clip's events (its `m_eventArray`: a
footstep, a sound, a body group set, each at a cycle with KV3 data) fire
as a sequence passes them, in a graph or played straight, once each
however the step falls (one at a clip's very start fires as it starts,
and a loop's fire again each time round). Managed hears them each frame
(`RunAnimationEvents`) and reads their data through the KeyValues3 slots,
now answered over any KV3 handed out (members, arrays, values, types). A
graph's tags (named by its tag manager) are on while a sequence's tag
span covers its cycle, while a state is current (or until its pose
finishes, as the state says), or while a selector's child is chosen;
managed hears each come on and go off (`DispatchTagEvents`), and a span
stepped clean over as one that came and went. Measured (`cargo test`,
from the download cache): the shotgun's `Reload_Shell` sets its
`shells_animated` body group to 1 at 0.022 and back to 0 at 0.533; the
crowbar's graph, told `b_attack`, turns `melee_swing` on, `melee_hit` on
and off within it, then `melee_swing` off. Under the real server (the
watcher, from tick 54): managed's `OnAnimTagEvent` hears the crowbar's
swing from 65.764s to 65.887s and its hit from 65.805s to 65.865s, and
the shotgun's reload reaches managed's own handler, which reads the event
and sets the body group (`SetBodyGroup`, never called before).

**Maps** (`engine2/src/world.rs`, `assets/vpk.rs`, `assets/entities.rs`).
A map is a pak (`maps/flatgrass.vpk`, Valve's VPK, read here) of its
world: its collision (`world_physics.vphys`), its entities
(`entities/default_ents.vents_c`) and its game objects (`world.scene`).
`CreateWorld` mounts the pak, so the engine's files find what's in it;
the world answers its folder and its entity lumps, each entity's keys
(Source 2's entity blob: keys by StringToken hash, typed values) as the
text managed converts; the collision is a physics resource managed loads
by name, made into shapes as a model's is, with the collision attributes
(tags) its shapes name. Sandbox's own map, Facepunch's flatgrass, is a
Steam workshop item now, which needs Steam; its last revision on
sbox.game's CDN is fetched with `tools/map.sh` into the project, and
`tools/sandbox.sh` points Sandbox's map at it. Measured: flatgrass's 249
entities (190 spawn points, lights, fog, soundscapes) and its collision
(1,246 hulls and two meshes over 12 surfaces) load; traces from above
land on grass at z 0 and on the spawn building's roof at 382; a player
joins, spawns on the roof and stands there.

A player runs its own copy of the world, and the map's too. A player of
a local project's map gets the game's code from the server but not its
pak: `ENGINE2_CONTENT` names folders it looks in for files (the pak
`tools/map.sh` fetched). Without it a player has no collision and falls,
as the server sees.

```sh
sh tools/map.sh facepunch.flatgrass ../sandbox/Assets
sh tools/sandbox.sh ../sandbox scenes/sandbox.scene
SBOX=../sbox-public sh spike.sh 300 +shimgame $PWD/../sandbox/sandbox.sbproj +shimhost
# once "Server started!":
(cd ../sbox-public/game && ENGINE2_CONTENT=$PWD/../../sandbox/Assets ./sbox-server +shimclient 127.0.0.1:27015 +instanceid 2)
```

What the game's components still can't do:

- **The first animation graphs' rest.** IK, look-at and foot locks aren't solved
  (their input passes through) and root motion isn't taken out. Nobody
  has compared a pose with Facepunch's engine: a graph runs as its nodes
  are read here. Footsteps, the events a player's walk would fire, are
  Citizen's, which comes only with Facepunch's closed download: the
  stand-in's walk fires its own (below).
- **Rolling resistance.** A surface's is kept but not simulated: Rapier
  has none.
- **Workshop maps.** A map that's only on Steam's workshop needs Steam
  to download; `tools/map.sh` takes the newest revision sbox.game's CDN
  still holds.

## What a client draws (begun)

Servers and headless players don't draw. A client will, and
`engine2/src/render/` is its start (the `render` feature, on by
default): models as s&box compiles them, read by engine2's readers and
drawn with wgpu (Vulkan here, through Mesa's lavapipe on a machine with
no GPU; WebGPU in a browser one day).

**The engine draws what managed asks for.** Managed asks a camera for
its view as pixels (`CameraComponent.RenderToBitmap`): it sets the native
camera renderer's position, angles, field of view and planes, gives it
its scene worlds (`AddSceneWorld`), and calls `RenderToBitmap`. Here that
draws every scene object made in those worlds and shown
(`SetRenderingEnabled`), at the transform and tint managed set, skinned
by the pose animation.rs gives its bones (each vertex's `BLENDINDICES`
and `BLENDWEIGHT`, through the model's bone remapping table), and the
maps in those worlds: each world node's objects (`world.vwrld_c`, its
nodes' `.vwnod_c`), the level's geometry batched by material. Textures
go to the GPU as their BC blocks where it takes them (decoded only
where it doesn't), each texture and material read once. Scene objects
deleted (`DeleteSceneObject`) go, their handles freed.

The sun is the world's directional light (`CreateDirectionalLight`,
turned by `SetWorldDirection`, which managed passes a rotation: it
shines along its forward), at the colour managed set (a map's
`light_environment`: its colour times its brightness). The sky is the
world's sky object (`CreateSkyBox`) drawn behind everything: its
material (`sky.shader`) names a cube texture, HDR in BC6H, kept in
Source 2's own axes (z up) and turned as the sky object is (a map's
`env_sky` turns it). Materials are one object per name, which answers
its name and its shader (`GetString("shader")`, read from the file: a
sky material is only taken as one if its shader is a sky's). The frame
is drawn in linear HDR, then exposed and tonemapped as s&box's
Tonemapping post-process does (`tonemapping.shader`, public): Hable's
filmic curve, its default, after Source's auto exposure (what puts the
pixel 2% of them are brighter than at 60% of white, within s&box's
default range, 1 to 3). A headless player has no tonemap system of its
own (managed makes none without graphics), so these are s&box's defaults;
`render` takes `RENDER_TONEMAP` (hable, aces, agx, reinhard, linear) and
`RENDER_EXPOSURE` (a scale). With them flatgrass's grass is the olive of
Facepunch's screenshots, where the fixed ACES curve before made it pale.

Measured: the headless player of Sandbox on flatgrass (with the map
package's materials beside its pak, `ENGINE2_CONTENT`), its watcher
asking the scene's camera for a frame every ten seconds: 266 objects
(259 of them the map's), every material and texture found, the map's
sun (towards 0.11, -0.59, 0.80: its `light_environment` at pitch 53,
yaw 101; colour 3.5 times 255 245 234) and its sunrise sky, the sun's
glow in it where the light comes from; the roof of the spawn building,
its scaffolding, the grass to the horizon, and the physgun in the
player's hand, posed by its animation graph. What isn't drawn yet:
local lights' shadows from what moves (the sun's are drawn, below) and
decals (particles and the UI are, below). A headless player has no tonemapper of
managed's (`Graphics.IsAvailable` is false with the empty render device):
the watcher's turning auto exposure off reaches nothing, and frames are
exposed as s&box's defaults would expose them (above).

**What's built at runtime is drawn** (`engine2/src/rendermesh.rs`). A
model made by managed's `ModelBuilder` (an editor mesh's faces, a
terrain's, a procedural prop) has what it was given, not only its
collision: its render meshes, bones (each given in its parent's space,
found by name whichever order they come in), attachments, mesh groups and
the body groups they make, LOD masks and hitboxes. It is the same kind of
model a file makes, so a game reads it through the same slots
(`Model.Bones`, `HitboxSet`, `Attachments`, body groups) and a scene
object poses it. The meshes are MeshGlue's: a vertex buffer kept as
managed wrote it, its fields described by managed's `VertexLayout`
(a semantic, an index, a format: s&box's ColorFormat is DXGI's numbering),
an index buffer, draw calls and their materials. The renderer reads them
as it reads a compiled mesh's buffers, and draws them again once managed
writes to a buffer (a lock hands it the buffer's own bytes).

Measured: a floor 64 square made through the slots, looked down on from
100 away with a 60° view, covers 36 pixels square of 64 (35.5 predicted),
in `materials/dev/reflectivity_30.vmat` from flatgrass's package
(`cargo test`, `ENGINE2_CONTENT`). Under the real server, a headless
player of Sandbox's zoo draws the level's 11 editor meshes, which it
didn't before: the floor and walls in their dev grid material and the
painted stripe across the floor, around the physgun in the player's hand
(31 objects a frame where there were 20).

**Skins and body groups.** An object shows what managed chose of its
model: the mesh groups its body groups pick (`ModelRenderer.BodyGroups`,
`SetBodyGroup` by a part's name; the model's default until then) and its
material group (`SetMaterialGroup`), each draw's material swapped for the
one in its place in that group. Measured (`cargo test`, s&box's download
cache and `tools/package.sh facepunch.soda_can`): the cola can covers the
same 2,857 pixels in each of its three skins and looks different in each;
the MP5 covers 815 as it comes, 689 without its magazine, 834 with its
rail mount on.

**A map is lit as it was baked.** A map compiled with baked lighting
(flatgrass is: `m_worldLightingInfo` in its `world.vwrld_c`) is lit from
it, as s&box's own shaders read it (`vr_lighting.fxc`, public in
sbox-public's `game/core/shaders`):

- **Its geometry, from its lightmaps.** Each texel names up to four
  lights (`direct_light_indices`) and how much of each reaches it
  (`direct_light_strengths`, stored as its square root), the shadows
  baked in; each is shaded as a dynamic light is, so the sun moves across
  a normal map. The light that bounced is the `irradiance`, with the
  "AHD" lightmap (`directional_irradiance`: how much of it comes from one
  way, and which) turning it by the normal map. The sun reaches the map's
  geometry only through them, as in s&box. Its place in them is each
  vertex's TEXCOORD3 (named in lower case), times the world's
  `m_vLightmapUvScale`.
- **Everything else, from its light probe volumes** (`env_light_probe_volume`
  and `env_combined_light_probe_volume`, managed's `SceneLightProbe`):
  each probe the light from six ways, stacked in the volume texture's
  depth (+x, -x, +y, -y, +z, -z: measured, the +z face the sky's and -z
  the ground's), and four lights with their strengths, as a texel of the
  lightmaps; read per pixel between the probes around it. Each object is
  lit from one volume, chosen as `CLightBinner2::ChooseLightProbeVolume`
  chooses it (Sandbox.SceneRenderer's port of it): one holding it over
  one that doesn't, then priority, then the nearest that touches it.
- **The lights they name** are found by bake index: managed's map loader
  gives each light the `bakelightindex` its entity has
  (`SetBakeLightIndex`, and a `bakelightindexscale` its colour is scaled
  by), and the camera lights the lightmaps and probes with the ones in
  its worlds.

Measured (`cargo test`, through the slots, as managed calls them, with
`ENGINE2_SAMPLE_MAP` naming flatgrass's pak and `ENGINE2_CONTENT` its
materials): looking straight down at the hall's north wall, the ground in
its shadow reads 35 and the sunlit grass beside it 88; with no light
given the sun's index, 63 and 71 (only the light that bounced; each frame
exposed on its own, so the darker one is brightened). All 27
of its probe volumes are built from what managed sets on them, and a
point in the hall is lit by the hall's own volume rather than the
map-wide one. Inside the hall, props are lit by its lamps and the light
from its doors, and not by the sun outside.

And materials as s&box packs them (`blendable.shader` is public too):
`complex`'s normal maps are hemi-octahedral, and blendable's textures
are packed by the material's `m_shaderVersion` (version 0: a plain
normal, `g_tRma` roughness, metalness, occlusion and reveal mask;
version 1: complex's normal, `g_tRma` metalness, occlusion and mask).
Read the other way, flatgrass's walls and floors were black. Now its
corrugated metal, brick, concrete and roofs look as in Facepunch's own
screenshots of it on sbox.game (their newer revision has another sky).

**What moves casts the sun's shadow.** A shadow map from the sun (2048
square, fitted to what casts within 4,000 of the eye), read nine taps at
a time a little off each surface, darkens the sun wherever it lands: on
what moves and on the map, its baked sun too. Only what isn't the map's
casts into it: a map's own objects were there when it was baked, so
their shadows are in its lightmaps (as s&box's cascades leave a baked
sun's static casters out). Measured (`cargo test`, flatgrass and the oil
drum, at a fixed exposure): the pavement on the far side of a drum from
the sun goes from 82 to 37, the near side stays 103.

**Glass, translucency and glow**, as `glass.shader` and
`vr_shared_standard_ps_code.fxc` (both public) draw them. What's opaque is
drawn first; then, farthest first, what isn't: glass (its default,
refractive kind) sees a copy of what's been drawn behind it, tinted by its
colour, less of it where it reflects at grazing angles, blurred as rough
as it is (`g_flBlurAmount`: s&box reads a mip of the copy, here a disc of
taps as wide); cheap glass (`F_CHEAP_GLASS`) and translucent materials
(`F_TRANSLUCENT`, opacity the colour's alpha times `g_flOpacityScale`) are
drawn over it. A self-illuminated material (`F_SELF_ILLUM`) glows where
its `g_tSelfIllumMask` says, 2^brightness times its tint. And metalness
comes from `g_tMetalness`'s green where a material has one. Measured: the
microwave's window and flatgrass's windows and skylights are glass now
(they were missing: the microwave showed its inside), and the hall's
strip lights glow.

**Particles and sprites** (`engine2/src/sprites.rs`, `render/sprites.rs`).
s&box batches every sprite, a particle's or a `SpriteRenderer`'s, into a
custom scene object of managed's (`SpriteBatchSceneObject`) that draws
itself: native asks each one in a camera's worlds to render
(`SceneCustomObjectRender.RenderObject`, by its handle) in its
translucent layer, with a render context that records. Its command list
uploads the sprites (`SpriteData`, 148 bytes each) and dispatches two
compute shaders, which run here on the CPU over the buffers' bytes, in
the order they're issued (`RenderTools.Compute`): `sprite/sprite_cs`
(each sprite's distance from the camera, one facing its velocity turned
on screen, a fast one's motion-blur copies appended) and `sort_cs` (a
bitonic sort of them by distance). Its one instanced draw of
`sprite_ps` is read back in the order its shader reads it (the sorted
ones farthest first) and drawn by our port (`render/sprites.wgsl`) into
the scene's HDR colour after what's translucent, tested against its
depth: billboarded to the camera (or turning about z only, or turned as
the sprite is), flipped, rolled, its texture by its bindless index (eight
a draw, split where a batch names more), tinted and overlaid (each RGB
stored around 128 with a shared exponent), cut off below its alpha
cutoff, faded near the camera, added or blended. Not yet: a texture's
sheet of frames, soft edges (`DepthFeather`), fog, refraction, text
sprites, and lighting as s&box's (a lit sprite takes the sky's ambient
and half the sun). Measured (`cargo test`, lavapipe): a white sprite 50
across, 100 in front of a 90° camera, covers a square half the frame
wide; rolled 45°, a diamond of the same area; three sprites and a
motion-blurred one's copies sort farthest first.

In the game (Sandbox's zoo, windowed under Xvfb): three batches every
frame, the physgun's glow at its muzzle and on its world model; grabbing
the office chair, five batches and 293 sprites, the grab's 130 sparks
where the beam meets the chair and the barrel's 152. Core's particle
textures (`textures/particles/flares/...`, `textures/shapes/spark2`) are
only their settings in sbox-public, their images coming with Facepunch's
download, so each is drawn as a soft round glow in its place: where it
is and how large, not its art.

**Lines** (`engine2/src/lines.rs`, `render/lines.rs`): a `LineRenderer`,
a beam, a particle trail (`SceneTrailObject` is one, though none was
seen in these runs). Each is a custom object too (`SceneLineObject`): its command list uploads its points (`LinePoint`:
position, normal, colour, width, texture coordinate) and dispatches
`line_cs`, run here on the CPU as the sprites' are: a row of vertices
across the line at each point (facing the camera, along the points'
normals, or round them as a cylinder, as many across as its
tessellation), quads joining each row to the next, and caps at its ends
(a triangle, an arrow's head, a fan of eight). Its draw takes its
vertices from a GPU buffer (`BindVertexBuffer`, recorded now, with the
bytes of the vertex and index buffers a draw reads), and is read back
as a line where `line_cs` wrote those vertices; drawn by our port of
`line.shader` (`render/lines.wgsl`) after what's translucent and before
the sprites: its material's colour texture times the vertex colour
(stored as gamma), cut where that leaves nothing, added, blended or
opaque (those first, writing depth). A material copied
(`CreateProceduralMaterialCopy`: the default line material each
renderer makes its own) keeps its source's name, shader and textures,
and takes the ones managed sets on it (`IMaterial2.Set`: `g_tColor`).
Not yet: soft edges against what's behind (`g_DepthFeather`), fog, the
material's normal map, roughness and metalness, wireframe; a lit line
takes the sky's ambient and the sun on the side it faces. Measured
(`cargo test`, lavapipe): a line along x seen from above has its width
across it in y, the quads joining its rows in `line_cs`'s order; a
triangle cap's point lies a half-width beyond its end, an arrow's tip a
width, a rounded cap's fan a half-width round it; a cylinder's ring
goes round its line. Drawn 40 wide at 100 from a 90° camera, a line
covers a fifth of the frame's height, orange as authored; added at half
alpha, half as bright; behind an opaque one, hidden.

In the game (the zoo, grabbing the office chair): the physgun's beam,
one line of 48 triangles from the muzzle to where it holds the chair,
added, its colour 1.9, 3.5, 4 (brighter than white) tapering to nothing
at the chair. Its material (`weapons/physgun/physgun_beam.vmat`) is
only its source in Sandbox's repository and its texture
(`textures/beams/beam_crack_01`) only its settings in sbox-public, so a
band across the line stands in for it, opaque in its middle and fading
at its edges: a beam's shape, not its crackle.

`render map` draws a map from its pak alone, its sun and sky as its
entities name them, lit by its lightmaps and probes (`RENDER_LIGHTMAPS=0`:
without), from any camera: the same renderer without a game.
`RENDER_PROPS` places models in it (`models/x.vmdl@x,y,z;...`), lit by
its probes.

```sh
ENGINE2_CONTENT=../sandbox/Assets/maps/flatgrass.vpk:../content-flatgrass \
  cargo run --release -p render -- map maps/flatgrass flatgrass.png -1200 900 300 8 -40
```

- **Meshes** (`engine2/src/assets/mesh.rs`): the vertex and index
  buffers a model's CTRL names (an MBUF block per embedded mesh, or a
  `.vmesh_c`'s VBIB), meshopt-compressed as s&box compiles them; each
  vertex's inputs by semantic and DXGI format. Normals come octahedral in
  a word's first twenty bits (measured against the faces around each
  vertex: 0.94 to 0.997 agreement over five models, where other readings
  of the same bits give 0.6 or less). LOD 0, the default mesh groups.
- **Textures** (`assets/texture.rs`): the `.vtex_c` header, its mips
  stored smallest first, each zstd- or LZ4-compressed as its extra data
  says; BC1 to BC7 decoded (texture2ddecoder), to RGBA8.
- **Materials** (`assets/material.rs`): the shader and its parameters.
  Of the 173 materials in a Sandbox server's cache, 158 are
  `complex.shader`, 8 `blendable`, 6 glass, 1 skin: no custom shaders.
- **Shaders** (`engine2/src/render/shader.wgsl`): our own `complex` and
  `blendable`, written from what their compiled textures hold and what
  s&box's public shader sources say of them: `complex`'s colour (its
  alpha the alpha test's mask, or metalness), normal (hemi-octahedral,
  roughness in blue), occlusion and tint mask; `blendable`'s layers (up to
  three here, each a colour, a normal and `g_tRma`, as its shader version
  packs them), each revealed by the vertices' paint (TEXCOORD4) against
  its mask as softly as the material says, and tinted where its colour's
  alpha says (by TEXCOORD5 too, with `F_USE_TINT_MASKS_IN_VERTEX_PAINT`).
  Lit by a sun and a sky, or a map's baked lighting (above); tangents
  from the surface's derivatives, as s&box's meshes carry none.

Measured against the thumbnails Facepunch's own engine rendered for
sbox.game, on seven of Sandbox's props (the TV, oil drum, office chair,
washing machine, microwave, traffic cone, wooden chair): each has its
shape, textures, colours and materials' character. What differs: the
lighting is a plain sky rather than a studio's reflections (the
microwave's glass shows its inside more brightly than theirs, which is
darker inside), and the office chair's back lacks a detail layer its
material has.

```sh
sudo apt-get install mesa-vulkan-drivers        # no GPU: lavapipe
sh tools/package.sh facepunch.tv ../content     # sbox.game's files, never committed
ENGINE2_CONTENT=../content cargo run --release -p render -- models/sbox_props/tv/tv.vmdl tv.png 35 15 512
```

`tools/package.sh facepunch.flatgrass <folder> '\.(vmat_c|vtex_c|vmdl_c|vmesh_c)$'`
fetches a map's materials and textures (outside the project: a project's
files are sent to its players). `RENDER_DEBUG` shows what the shader read (1 base colour, 2 normal, 3
occlusion, 4 roughness, 5 the light that bounced, 6 the direct light).

## Playing, in a window

`engine2/src/window.rs`. Run as a game with a window (`+shimwindow`: no
console app), the engine makes its window and draws to it as s&box's own
client does, and this library answers it:

- **SDL3's window**: the startup splash and the game's window are
  winit's, made on a thread of their own (X11, Wayland and Windows allow
  it; macOS doesn't yet), shown, sized, placed, focused, the splash's
  pixels shown as managed draws them. Its OS handles are read on that
  thread when it's made (Windows hands them out there only), and the
  renderer makes its surface from them.
- **Its input**: keys (as SDL's scancodes and a US layout's keycodes),
  text, the mouse's position, buttons and wheel, focus and closing, as
  SDL3's 128-byte events for managed to poll; mouse look (relative mode)
  holds and hides the cursor and sends the mouse's own motion.
- **Each frame**: native's frame asks managed for its output
  (`EngineLoop.OnClientOutput`): the main camera renders to the window's
  swap chain (`CCameraRenderer::Render`), drawn by `render/`, and is
  shown at `Present`, through a wgpu surface on the renderer's device.

Measured, under a virtual display (Xvfb) with xdotool at the keys: the
player of Sandbox's zoo opens a window and draws its first-person view in
it each frame (0.5 s a frame at 640x360 on lavapipe, which is a CPU);
holding W walks it 197 forward, which the server sees (`at 197,-0,2`);
moving the mouse turns the view.

```sh
sh tools/play.sh            # the zoo; or: sh tools/play.sh flatgrass 1920 1080
```

`play.sh` hosts with `tools/sandbox/ShimWatch.cs` in, as the tests do: 20 s
after the server starts it has broken the TV, and at 30 s blown up the oil
drum beside the car, which leaves the level and falls for good.
`SHIMWATCH=0 sh tools/play.sh` leaves the watcher out.

And it's heard: a player's mix goes to the default sound card (cpal:
ALSA, WASAPI, CoreAudio), queued no more than 150 ms ahead and converted
to the card's rate; a machine with none notes so and carries on
(`ENGINE2_AUDIO_DEVICE=none` to skip it). Heard on a real machine's card
through `tools/play.sh` (Linux, ALSA's default, by ear: nothing measures
it); the conversion by `cargo test`.

Each frame is drawn straight into the window's surface (its tonemap pass
renders to the surface's sRGB view), nothing read back but what auto
exposure measures. On lavapipe that took a 1280x720 frame from 1.2 s to
1.05 s; on a GPU the round trip it saves is most of a frame.

**What a frame costs.** `RENDER_PROFILE` submits each stage of a frame and
waits for it, and says every 30th frame how long each took. Measured in
Sandbox's zoo at 960x540 on lavapipe (a CPU, its four cores shared with the
server): the opaque pass was 950 of a frame's 1,050 ms (the sun's shadow
map 37, what isn't opaque 30 to 45, exposure 5, the tonemap 4, the
frame's setup 1; the UI 1 to 2 ms of the CPU's and 30 of the GPU's, as the
census line says). Lavapipe multisamples on the CPU: a model drawn 960
square takes the opaque pass 63 ms at 4 samples and 23 at 1. So a software
adapter draws at one sample a pixel and a GPU at four (`RENDER_MSAA` says
otherwise): in the zoo the opaque pass is 600 to 690 ms and the frame 610
to 730. What's opaque is drawn nearest first, the alpha test's discard in
a pipeline of its own, so a rasterizer can turn away what's hidden before
shading it; in the zoo that changes nothing measurable (its floor and
walls cover the frame about once), and what's left is shading each pixel
on a CPU.

**On a real GPU.** Measured in Sandbox's zoo at 1280x720 on an RTX 3060 Ti
(NVIDIA 595.99), an i5-6600K's four cores shared with the server, over 13
minutes of a person playing on a real display: about 23 frames a second
(17,149 frames in 807 s, loading included; 23 over ten seconds sampled
late), where lavapipe took a second a frame. The `window frame` line, from
asking for the surface's texture to the end of the camera's frame (not the
UI, the present or managed's own frame), was 26 ms at the median, 32 at
p95, 37 at p99 and 55 at worst (570 samples, each 30th frame, leaving out
the first two: 201 and 128 ms). The GPU was 27 and 34% busy when sampled,
in a low power state (P5, 36 W), 214 MiB of its memory the client's; the
client used 127% of a core and the server 55%. That points away from the
GPU, towards the CPU's side of a frame, and the surface is Fifo (60 Hz
here), so a late frame waits for the next interval.
Walking and looking work by hand too: the server saw the player go to
`-155,-190` and `142,-35`, on the floor.

With the watcher out and a person at spawn, then walking about (30 s
sampled, so not the frames above): 31 frames a second, the `window frame`
line 23 ms at the median and 30 at worst. `RENDER_PROFILE` says what that
is, 23.5 ms on average over 48 samples:

| | ms |
| --- | --- |
| exposure | 15.5 (p95 17) |
| setup | 3.3 |
| opaque | 1.9 |
| shadow | 0.9 |
| sprites | 0.9 |
| translucent | 0.8 |
| tonemap | 0.2 |

Drawing the frame was 8 ms. Auto exposure was the rest: each frame the whole
HDR frame (7.4 MB at 1280x720) was copied to the CPU and waited for, and a
quarter of its pixels read as half floats, on the frame's thread.

So a window's exposure no longer waits. Every 50 ms a frame copies what it
drew, a thread of its own reads about 57,600 pixels of that, and each frame
shows with what was last read, so it's a few frames old. (An image read back,
a thumbnail say, still measures itself.) The half floats are read from their
bits. A window's targets are kept from frame to frame. And the 60 Hz pacing
counted from after managed's frame, so managed's time came on top of it: a
frame now shown is paced by the display, and one that wasn't, like a server's
frame, by what's left since the last frame ended.

`ENGINE2_FRAME_TIMES` says where whole frames go, every 60 frames, only
reading the clock. In the zoo at 1280x720, the watcher out, a person walking
about, ms a frame:

| | before | exposure not waited for | and the rest |
| --- | --- | --- | --- |
| frames a second | 28 | 39 | 59 |
| whole frame | 35 | 25 | 16.7 |
| managed | 9.4 | 8.6 | 14.2 |
| gather | 0.7 | 0.2 | 0.1 |
| record | 3.6 | 2.6 | 0.7 |
| exposure | 18.3 | 2.5 | 0.2 |
| tonemap and UI | 2.8 | 1.4 | 1.1 |
| pacing | 0 | 9.7 | 0 |

Native's part of a frame is now about 2 ms. `managed` in the last column is
mostly waiting: the display paces the frame there, and the main thread uses
36% of a core.

On flatgrass, a real map (262 objects, its sky and lightmaps drawn), at
1280x720 and nobody moving, it's 59 frames a second too. Past loading (4,080
frames): 16.9 ms a frame on average, p95 17.5 to 30, 80 at worst, 4 of 68
stretches of 60 frames holding a frame over 33 ms. Native's part is about
10 ms (record 5.2, UI and its tonemap 2.2, gather 1.1, exposure 1.1) and
the main thread uses 71% of a core. Each object gets two new buffers and a
bind group every frame, and what's off screen is drawn too: both are next.
The server holds 60 ticks a second (598 in ten seconds), no thread of its
over 9% of a core. Getting in is the slow part: the first frame's wait is
49 s (38 in the zoo), mostly managed, with 147 packages installed in that
run, then freezes of 2.5 s and 7 s as the world first draws. Not measured
yet: walking the map, or a crowd of props.

**The UI and HUD** (`engine2/src/gpu.rs`). s&box draws all of it with one
bindless shader (`ui_cssbox_batched.shader`, public, about 3,000 lines with
its includes) over GPU tables, text included: glyph outlines in buffers,
covered analytically per pixel. A windowed client says it has a device
(`ENGINE2_GRAPHICS=0`: the empty one, as a server or a headless player
has), and managed's GPU paths wake with it: render attributes keep their
values, GPU buffers their bytes, materials made from
a shader their shader, textures and samplers have bindless indices; and
each frame the camera's view gets managed's UI hook (`AddUIHook`), whose
layers run with a render context that records what they draw. Measured:
Sandbox's HUD arrives as one instanced draw of `ui_cssbox_batched` a
frame, 33 boxes (272 bytes each, as the shader declares them): a line of
text, 16 green glyphs over 16 shadows, in its box. A draw keeps each
buffer's bytes as they were when it was made (managed refills its tables
between draws, as a GPU would see them).

And it's drawn (`render/ui.wgsl`, `render/ui.rs`): the shader ported to
WGSL, its tables read as words as HLSL packs them, each instance placed by
its transform and blended in gamma space over the frame (UIGammaOutput: a
colour stays as it was authored, and blends as a browser blends):

- **Boxes**: rounded rects (each corner its own ellipse) with their
  background colour, image or gradient, a tile sized, placed, repeated
  and turned as `background-size`, `-position`, `-repeat` and `-angle`
  say. Gradients are linear (by angle, or towards a corner, leaning with
  the box), radial (the four CSS sizes, circles and ellipses) and conic,
  their stops in pixels or fractions, interpolated premultiplied as the
  web does. The background is cut back to the padding, content or text box
  (`background-clip`), then the border goes over it: each side its own
  colour, the corners split along their diagonal and antialiased on the
  join; dotted, dashed, double, groove, ridge, inset and outset (a pixel's
  place along the border's midline, around its elliptical corners, as
  `border_style.hlsl` walks it); or a nine-slice `border-image`.
- **Shadows** (`box-shadow`, outset and inset): the box's shape blurred by
  a gaussian, evaluated analytically (each row a difference of error
  functions, eight rows integrated, as `rounded_rect.hlsl` does after Evan
  Wallace). **Outlines** (`outline`, and its offset).
- **Glyphs**, covered from their outlines (Lengyel's dual ray method, as
  `ui/text.hlsl`), blurred for `text-shadow`, coloured by a text gradient
  where there is one.
- **Clip stacks** (`overflow: hidden`, a rounded panel's corners): each
  instance's chain of up to four rounded rects a link, each through its
  own transform, the pixel's footprint carried into it, antialiased; and
  the inverse one that keeps an outset shadow out of its panel.
- **Panel opacity**, and the four blend modes (`D_BLENDMODE`: alpha,
  multiply, lighten, premultiplied).
- **Backdrops** (`backdrop-filter`): a UI layer's draws are kept in order
  with what else it does, a draw that carries its own vertices
  (`RenderTools.Draw`: managed's `DrawQuad`) and a grab of what's been drawn
  so far (`ResolveFrameBuffer`: `GrabFrameTexture`). At a grab the UI's pass
  ends, the frame's copied into a texture and each mip level below drawn
  from the one above (a 2x2 box, then a binomial over the level's own
  texels, as s&box's `downsample_cs` builds it). A backdrop's quad
  (`ui_backdropfilter.shader`, ported: `render/backdrop.wgsl`) reads it at
  LOD √(blur / 2), then sepia, invert, contrast, hue-rotate, saturate and
  brightness, tinted, inside the panel's rounded rect or shape.

The shader is bindless in s&box: a box names its image by its texture's
bindless index. Here a draw binds eight textures (WebGPU allows sixteen a
stage), found by that index, and a draw whose instances name more is split
where they outgrow them, in order, so what's drawn over what is unchanged.
Samplers' address modes (wrap, mirror, clamp, border) and point filtering
are applied in the shader. The textures are a file's, or ones managed
makes (`FindOrCreateTexture2`: an image it decoded, an SVG it drew, a
thumbnail it downloaded), kept as data, their description and pixels, put
on the GPU again after each write (`AsyncSetTextureData2`, `ClearTexture`).
A texture is now its own binding (`GetBindingPtr`, which managed caches
its wrappers by) and reports its size (`GetTextureDesc`): before, every
texture was 0 by 0.

Measured (`cargo test`, on lavapipe): a gradient down a box runs from red
to blue, half and half at its middle; a box clipped to its top-left
quarter shows only that; a shadow blurred 8 is brightest in its middle
and fades past its shape's edge; a 2x2 image fills its box point-sampled;
an outline sits 2 to 4 past its box; a border takes each side's colour,
dashes run about half on and half off, and a double border is line, gap,
line. In the game (Sandbox's zoo, a windowed player under Xvfb at
960x540, xdotool at the keys): holding Q opens the spawn menu, 851
instances a frame (674 glyphs, 130 boxes, 33 gradients, 21 borders, 14
images), every one under the root's clip: its tabs, the spawnlists down
the left, the grid of tiles cut off at the bottom of its scroll panel, the
tool list with its blue section headers, the Elastic tool's sliders and
its checkbox. Tab shows the scoreboard: the server's name, its blue
header, the player's row with kills, deaths and ping.

**The spawn menu's pictures.** Its tiles are images: a spawnlist's props
are cloud packages, each tile the package's thumbnail from sbox.game
(fetched by managed, decoded, made a texture); a weapon's is rendered
here, Sandbox's `ThumbnailCamera` framing its prefab in a scene of its own
with studio lights, through this library's camera (`RenderToBitmap`, 512
square), read back into managed's bitmap, resized and made a texture.
Three things stood between them and the screen:

- a texture's size is read through `GetOnDiskTextureDesc` (managed's
  `Texture.Width`), which gave nothing: every texture was 0 by 0, so an
  image's `background-size: contain` worked out to NaN (its aspect 0 / 0)
  and each tile showed one texel of its image all over;
- a camera's background colour never reached the renderer
  (`SetRenderAttributes`, its `clearColor`): a thumbnail's backdrop, which
  `ThumbnailCamera` asks to be transparent so its fit can find the weapon
  in it, came back the renderer's opaque grey;
- managed sizes and centres its first window by the display's bounds,
  asked before there's a window to ask the monitor of: they were a
  1920x1080 guess, and under a smaller display the window could stay off
  centre. The primary monitor is asked now.

Measured, in the same game: the construction props' tiles show their
props (the pipe valves and lever, the metal doors, the blue barrel, the
gas bottles, the extinguisher, the kegs, the barriers, the fences); the
Weapons tab shows each weapon's thumbnail (the M4A1, the RPG, the
crowbar, the grenade, the pistols, the sniper rifle, the physgun, the
MP5, the shotgun, the toolgun), each framed and lit as its prefab's camera
says, on transparency, and below them the community items' from
sbox.game. `ENGINE2_FRAME_DUMP=<folder>`
writes the first frames a camera rendered to a bitmap and lists what each
placed; `ENGINE2_UI_DEBUG` lists the HUD's image instances.

Material Icons, the icon font s&box's UI names (each icon a ligature of its
name), isn't in sbox-public: it comes with Facepunch's download. It's
Google's (Apache 2.0), and `tools/setup.sh` fetches it into the
checkout's `core/fonts`, where the game loads fonts from; the spawn menu's
lists show their icons where each showed its name ("construction",
"person").

Backdrops, measured (`cargo test`, lavapipe): over a checkerboard of
4-pixel squares, one blurred 10 runs them together into their mean, 128
throughout its middle; what's outside it and in its rounded corners stays
as it was; one inverted turns each square to the other. In the game:
Sandbox's FreeCam (J) hides the HUD, as it means to, and its overlay is
transparent until Tab is held (`opacity: 0` but for `.active`); held, its
panel of sliders shows over the scene, blurred behind it (a windowed
player of the zoo under Xvfb). Its other backdrops are its full-screen
popups (a resource picker's) and its signals.

**Tags choose what a camera draws.** Each scene object keeps the tags
managed gives it (`AddTag`, `RemoveTag`, read back by `HasTag`,
`GetTagCount`, `GetTagAt`: each scene object class's copy of them), and a
camera its render and exclude tags (`AddRenderTag`, `AddExcludeTag`): an
object with an excluded tag isn't drawn, nor, where a camera names tags to
draw, one with none of them. Measured in the zoo: in third person (X) the
camera excludes `firstperson` and `viewer`, and the viewmodel's arms and
physgun, which drew floating in front of it, are left out. In FreeCam the
camera excludes only `ui`: Sandbox's player puts `firstperson` back each
time it composes the camera (`Player.Camera.cs`, when not in third
person), so the first-person arms stay where the player's eyes were, as
the same C# would leave them on Facepunch's engine. `ENGINE2_FRAME_DUMP`
says each object's tags, the camera's, and what was left out by them.

**Render targets: Sandbox's HUD.** Its gameplay HUD (`HudCanvas`) paints
into an RGBA16F texture of its own, in a command list on the camera after
the viewmodel; blits a glow from it (`hud_glow.shader`, twice, into two
half-size targets: what's brighter than white, blurred across, then down);
then in the UI composites both over the frame with a grab and
`hud_composite.shader`, scanlines and all. Each frame the camera's stages
that draw over the frame now run, in the pipeline's order, each as a layer
of its own (`AddUIHook`): after the viewmodel, after post processing (the
camera's `Hud`, where a weapon draws its crosshair), the UI, and after it
(its `Overlay`). A render context keeps what it draws into
(`BindRenderTargets`, `RestoreRenderTargets`, and the viewport managed sets
with it), a texture made with `TSPEC_RENDER_TARGET` says it is one
(`IsTextureRenderTarget`: `RenderTarget.From` threw without it), and
`Clear` is recorded where it falls. The renderer draws each run of draws
into its target on the GPU (a float target as `Rgba16Float`), clears where
managed cleared, grabs from what's being drawn into, and keeps the targets
from frame to frame for what reads them, by bindless index or by the
attribute that names them. A draw now has its layer's attributes under its
own, as native gives them (the UI layer's `UIGammaOutput`). Sandbox's two
HUD shaders are its own (MIT), and are ported (`render/hud.wgsl`), as the
UI's are; a game's other shaders aren't drawn yet.

Measured (`cargo test`, lavapipe): a box four times brighter than white,
painted into a float target, glowed and composited over mid grey: 255
inside it, its glow beside it falling from 252 to 159 over three pixels,
the grey as it was (128) far from it and above it (the first pass blurs
across only). In the game (Sandbox's zoo, a windowed player under Xvfb at
960x540): the HUD's paint (a clear, a batch of 15 boxes and glyphs) into
its 960x540 target, the two glow blits into 480x270, then the composite in
the UI, every frame; the vitals show at the bottom left ("HEALTH 100" in
orange, haloed by their glow) where nothing did. And after post
processing, the physgun's crosshair: its targeting dot at the middle of
the screen, its beam's colour at a fifth of its opacity.

**Panel layers.** A panel with `filter:`, `mask-image` or a drop shadow
is painted into a layer of its own (a render target, as the HUD's), then
put on what's under it (`Painter.Composite`): a quad of
`ui_dropshadow.shader` for each shadow, one of `ui_borderwrap.shader` for
a `border-wrap`, then the layer through `ui_filter.shader`. The three are
ported (`render/hud.wgsl`, from s&box's MIT shaders): CSS's colour filters
on sRGB values in its order (contrast, sepia, invert, hue-rotate,
saturate, brightness) and the tint, `mask-image` by luminance or alpha
with its offset, size, angle and repeat, the shadow's offset alpha, the
border's ring of 32 taps. s&box blurs from the layer's gaussian mip chain;
a layer here has one level, so a blur is summed from it directly, taps
0.6 sigma apart out to 3 sigma. Measured (`cargo test`, lavapipe): a red
box in a layer, composited over grey with `drop-shadow(4px 4px 0 black)`,
`border-wrap(3px blue)`, `saturate(0)` and a mask white on its left half:
the box grey at red's luminance (54, 54, 54), gone where the mask is black
(the border under it showing), blue two pixels outside it, black where the
shadow falls, the grey untouched beyond.

Not yet: `border-shape`'s shapes and paths (ShapeIndex; drawn as the
rounded rect), world panels (a nameplate in the world), and a layer's
clip (`PainterScissorIndex`: a composite isn't scissored).

## A community game: Ape Tavern's Grubs

Grubs (github.com/apetavern/grubs, MIT) is a Worms-like artillery game,
not Facepunch's: its terrain is a 2D signed-distance field (Ziks'
`libsdf`) built, meshed and carved at runtime, its sky, water and effects
its own shader graphs. Its repository has the code and source assets; the
compiled ones (models, materials, textures) are in its published package
on sbox.game, fetched as Sandbox's map is, never committed here.

```sh
git clone https://github.com/apetavern/grubs ../grubs
sh tools/grubs.sh ../grubs ../content-grubs     # SHIMWATCH=0: no watcher
ENGINE2_CONTENT=$PWD/../content-grubs SBOX=../sbox-public sh spike.sh 600 +shimgame $PWD/../grubs/.sbproj +shimhost
# once "Server started!":
(cd ../sbox-public/game && ENGINE2_CONTENT=$PWD/../../content-grubs:$PWD/../../grubs/Assets ./sbox-server +shimclient 127.0.0.1:27015 +shimwindow +instanceid 2)
```

Measured, with nothing in this library written for it: its server loads
the game in 9.8 s with no exceptions, starts its Free For All mode, builds
the terrain's mesh and collision (`IPhysicsShape_UpdateMeshShape`) and
listens; a player joins in a window and gets the game's code from it.

Two things it needed:

- A camera drawn into a texture (`CCameraRenderer_RenderToTexture`, for a
  `ScenePanel` or a camera's `RenderTarget`). Grubs' landing screen is a
  ScenePanel showing its `main_menu.scene`, and its lobby a camera's
  preview of the terrain; until drawn, a render target is the magenta
  managed makes it with, and the whole screen was. Now drawn as
  `RenderToBitmap` is and written into the texture in its format: the
  menu's scene (the grass, the barrel, the revolver, the toolbox) fills
  the window, 310 ms a frame on lavapipe with the preview drawn too.
- Its repository has both `Assets/` and `assets/`, one folder on Windows
  and two on Linux, where only `Assets/` is mounted: copying one into the
  other finds the two particle prefabs that were missing.

Its UI is panel layers throughout (drop shadows on most panels,
`border-wrap` outlines, the team's health bar a `mask-image`), drawn now
(above). Measured under Xvfb at 1280x720: the lobby ("Lobby", "Free For
All", the player's card) over the menu's scene, and its terrain preview,
a camera of the generated terrain drawn into a texture and composited
through a layer. A dedicated server is the host, so no player is shown
START; `tools/grubs.sh` puts a watcher in its scene
(`tools/grubs/ShimWatch.cs`) that starts the match once a player has sat
in the lobby, as the lobby's SANDBOX button does for a host alone. In the
match: two grubs spawned (150 health) and standing on the terrain's
collision, the turn and its clock, the HUD (the key hints, the turn's
banner and countdown, the wind, the health bar at 100%), the inventory
opened with Q and the bazooka equipped from it ("Attempting to equip
Bazooka"), a grub walked by holding D (x -852 to -837, as the server saw
it), a health crate picked up (150 to 175).

A weapon fired, and the terrain carved. Firing first threw in Grubs'
charge gauge (`Materials.GetOriginal(0)` was null): a model's materials
(`Model.Materials`, `CModel_GetMaterialIndexCount` and its kin) were
answered with none. They're its first material group's now, each the
material object of its name (or, in a model built at runtime, the one a
draw was given). Measured: the bazooka equipped from the inventory,
charged (the gauge at its muzzle), fired, its rocket in flight and its
explosion; the terrain carved 3 times before (the map's making) and 9 after,
on the server and on the player alike (`ShimWatch` counts Sdf2DWorld's
modifications on each, so the crater reached the player over the network).

Driving a window under Xvfb, what looked like input going missing wasn't
this library's (`ENGINE2_INPUT_DEBUG=1` traces each focus change,
crossing, key, button and relative-mode change the window gets):

- With no window manager, no window is ever given the keyboard's focus:
  winit says `Focused(false)`, keys reach no window, and managed, whose
  game takes keys only while its window has focus, hears none. `xdotool
  windowfocus` gives it; a desktop's window manager does at start.
- Xvfb repeats a held key: a toggle (the inventory's Q) held a second
  toggles it several times. `xset r off`.
- A press and its release inside one frame (300 ms on lavapipe) is a
  button down and up before the game looks: managed's per-frame input,
  s&box's own behaviour, not missed here. Hold for longer than a frame.
- While the game shows a cursor (an inventory open, and for a moment after
  while the pointer is over it), a click is the UI's, and a motion made
  while the mouse is captured is undone when it's released (managed puts
  the cursor back where capture began). Move off the UI and wait for
  `relative mode on` in the trace before firing.

The inventory's icons (`models/weapons/*.vmdl.png`) aren't found by
`Image.Load` on a player, which reads managed's own file system, not
`ENGINE2_CONTENT`. Its own shader graphs (the terrain's triplanar, the
sky, water, fire) are drawn as plain materials: the terrain grey, the
water pink.

## A build players install

`tools/build.sh` makes a game into one folder that runs on a Linux machine
with nothing else: no .NET SDK, no sbox-public checkout, no Rust. In it:

- `dotnet/`: Microsoft's .NET runtime, the shared framework the server's
  runtimeconfig names and the host that finds it (80 MB), not the SDK.
- `game/`: s&box's game folder as `tools/setup.sh` built it, the managed
  engine and its content, without the editor, the samples, the API docs or
  `bin/win64`'s closed natives; `libengine2.so` without its debug info,
  SkiaSharp and HarfBuzz.
- `project/`: the game. Its server compiles its code, as s&box's does; a
  player is sent it.
- `content/`: what `--package` brought from sbox.game, which a player reads
  from disk (`ENGINE2_CONTENT`).
- `host` and `play`: the server, and a player joining one in a window.
  Each runs from wherever the folder is.

The packages a game names on sbox.game are what a player still downloads:
the server lists them when the player joins, and they install into
`game/download/` from sbox.game as s&box's own client installs them, kept
for the next time. A build carries only what `--map` and `--package` name,
and a build you ship carries only content you may ship.

```sh
SHIMWATCH=0 sh tools/sandbox.sh ../sandbox      # no test watcher in a build
sh tools/build.sh ../sandbox ../sandbox-build --package 'facepunch.flatgrass=^materials/dev/'
../sandbox-build/host                           # on 27015
../sandbox-build/play 127.0.0.1:27015           # or best --servers <shard list>; -width/-height
```

Measured on Sandbox's zoo: a 592 MB folder (the game's project 269 MB, the
engine's folder 244, the runtime 80), copied to `/opt` and run with
`/home/user` and `/root` emptied (the SDK, the checkouts and cargo gone) and
a bare environment. With no network at all (the build before its library
was stripped), the server started in 42 s, a player joined it, and its
window drew the zoo and the HUD at 14 to 36 ms a frame after the first
(640x360, lavapipe), only without the packages from sbox.game: 11 objects.
Online, the server started in 38 s, the player installed the game's 147
packages (123 MB) at the door and drew the same frame as the development
checkout does: 29 objects, the physgun in hand, and the same 188 files not
found (core's sounds and skybox, which come with Facepunch's closed
download).

A machine wants, besides, what any desktop has: ALSA (`libasound2`), a
Vulkan driver (`libvulkan1` and the GPU's, or Mesa's), and for the window
`libxkbcommon-x11-0` with X11 or Wayland.

**Through the Elo Pros launcher.** `tools/depot.py` makes a build into what
the launcher installs (elo-pros-launcher `docs/LAUNCHER.md` §3): a depot,
every file's path, size and sha256 with the one command that starts it, and
a manifest whose native row names it. The command is the build's `play`,
given the server the player chose (`{server}`) and the title's shard list
(`{servers}`); with none chosen, `play` joins the busiest server on that
list (`+shimclient best`). `ENGINE2_ELO_GAME` is the title's slug, so the
launcher signs a sign-in for it. A depot names files, not links, so
`libengine2.so`'s two module names are copies. The digest a notary commits
is the launcher's (`elo digest`).

```sh
python3 tools/depot.py ../sandbox-build ../sandbox-depot --slug sandbox --name Sandbox \
  --base https://<where you serve it> --servers https://elopros.com/api/launcher/servers/sandbox
elo install https://<where you serve it>/manifest.json
elo play sandbox
```

Measured end to end with the launcher's own CLI (`elo` 0.6.11, built from
scry-forge's `launcher-rs`): the depot (16,093 files, 583 MB) served over
HTTP on loopback (`--allow-insecure`; a real root is https), a copy of the
build hosting with sign-ins required and writing its shard-list row there,
and engine-shim's stand-in launcher (test key 9) answering at the default
socket where `elo-gui` would. With `/home/user` and `/root` emptied as
above, `elo install`
fetched and hashed every file into `~/.local/share/elo/games/sandbox/`,
`elo verify` matched all 16,093, and `elo play` with no server chosen
started `play`, which read the shard list, joined `Sandbox at
127.0.0.1:27015 (0/32, of 1)`, and signed in through the socket: the
server took the player as their wallet (`online.json`: `0xf7ed…fa5c`) and
the window drew the zoo at 1280x720. One thing a server box serving its
depot from Python's `http.server` needs: `--protocol HTTP/1.1`, or the
launcher's reused connections are cut after the first file.

**For Windows** (`--platform win-x86_64`), cross-compiled from Linux
(`apt-get install mingw-w64`, `rustup target add x86_64-pc-windows-gnu`).
`engine2.dll` builds from the same source and imports only Windows' own
DLLs. The folder has Microsoft's .NET runtime for Windows, the same managed
engine, and in `bin/win64` this library alone (as `engine2.dll` and the two
module names) with SkiaSharp's and HarfBuzz's Windows natives: none of
Facepunch's closed ones. `host.cmd` and `play.cmd` start it (668 MB for
Sandbox). Its depot starts the folder's own `dotnet\dotnet.exe` (a PE,
Microsoft's) in `game\`, with the content folders and the title's shard
list in its environment; an empty `{server}` joins the best on that list.
Two things it needed: s&box loads `bin\win64\steam_api64.dll` itself on
Windows, which the patch now skips when there's none (Steam's imports go
unanswered, as on Linux), and winit gives a window's handle out on its
own thread only (above).

```sh
sh tools/build.sh ../sandbox ../sandbox-win --platform win-x86_64 --package 'facepunch.flatgrass=^materials/dev/'
python3 tools/depot.py ../sandbox-win ../sandbox-win-depot --platform win-x86_64 --slug sandbox --name Sandbox --base https://<where>
```

Measured under Wine 9.0 on this Linux box, not on Windows: the Windows
server (`host.cmd`) loaded Sandbox and listened, and the Windows player
(`play.cmd 127.0.0.1:27015`) joined it and drew the zoo as the Linux build
does (29 objects, the physgun in hand, the HUD), at about a second a frame
through Wine onto lavapipe. One thing in that run isn't what ships: this
machine has no IPv6, so the sockets fell back to IPv4, where quinn-udp
reads `IPV6_V6ONLY` and sets the ECN and don't-fragment options, which
Wine 9 doesn't implement (Windows does); the run used a local copy of
quinn-udp that carries on without them. Not yet run on Windows itself,
nor the sign-in's named pipe or the launcher there.

## Publishing a game on Elo Pros

What it takes for a player to run `elo install <slug>` and `elo play
<slug>` against a server we host: the builds on the origin, and the server
on the game box.

**The builds, on the origin** (`tools/publish.sh`). From one or more
`tools/build.sh` folders, it stages what scry-forge's `meter/launcher.py`
serves: each platform's depot at `depots/<slug>/<build>/<platform>/` with
the bytes beside it and its root on the origin's own route
(`/api/launcher/depot/<slug>/<build>/<platform>/files`, so the notary's
digest and the download agree), the `published.json` that makes them live,
and the title's manifest for scry-forge's `data/launcher/`, a native slot
per platform and its shard list at `/api/launcher/servers/<slug>`.
`PUBLISH.txt` says the copy in order (the pointer last: a build is live
when `published.json` names it, never because its directory is there).
`depot.py` leaves out what a build writes when it runs (`game/data`,
`logs`, `download`), so a folder that has been played ships as it was
built.

```sh
sh tools/publish.sh sandbox Sandbox ../stage ../sandbox-build ../sandbox-win
```

**The server, on the game box** (`deploy/`). `install-server.sh <slug>
<build> <host> [port] [status port]` installs a Linux build as
`shim-server@<slug>` (systemd, its own user, its folder and
`/var/lib/elo-shim/<slug>` the only places it writes), with its settings in
`/etc/elo-shim/<slug>.env` (`shim-server.env`: sign-ins required for its
address, its certificate, its host key, its shard row, its status, `+port`)
and prints what's left: the certificate (`letsencrypt-hook.sh`, also the
renewal hook), nginx's two locations for its status (`nginx-status.conf`:
the origin asks a shard's `status_url` over https on the host its `addr`
names), the firewall, and its shard row copied to the origin. Run again
with a new build to update it; its settings, key and row stay.

Measured here: both builds staged for a local origin and served by
scry-forge's own router (its manifest route filled both native rows,
`depot_state: published`, with their digests); `elo install sandbox` by
slug from it, in the clean namespace, fetched and verified all 16,092
files and `elo play --dry-run` named the title's shard list. That install
first took 8 files a second, because the router re-validated the whole
depot on every file request; scry-forge now parses a depot once per
document (its `claude/laughing-brown-grojb1` branch), and the same install
and verify took 34 s. The server, installed from the staged Linux depot
with a stand-in for systemd and certbot and run as its unit runs it: as
`elo-shim`, listening with the given certificate, its host key made, its
row written (`status_url` https on its own host) and `status.json`
answering on loopback for nginx.

## A game's own shaders: shader graphs

`engine2/src/assets/shadergraph.rs`, `render/graph.rs`, `render/graph.wgsl`.
s&box compiles a game's shaders with the closed `vfx_vulkan`, so until now
a material on a shader of the game's own was drawn as `complex`: grey.
Most of a creator's shaders, though, are made in s&box's graph editor, and
a graph (`.shdrgrph`) is plain JSON beside the shader it was compiled
into. The compiler that reads one is open too (sbox-public's
`game/addons/tools/Code/ShaderGraph`, its nodes in
`game/editor/ShaderGraph/Code/Nodes`, MIT), and what it writes ends by
filling in a material and handing it to `ShadingModelStandard::Shade`. So
a graph needs none of s&box's lighting here:

- **Translated** (`shadergraph.rs`). Each node as `GraphCompiler`
  compiles it, into WGSL: the same inputs in the same order, the same
  defaults, the same casts between one and four components. 80 kinds of
  node: the arithmetic, the vector ones, textures (plain and triplanar,
  colour and normal), parameters, branches, time, the noises, the blend
  modes, tile and offset, normals between tangent, object and world
  space, colour spaces, polar coordinates, and what a pixel knows of
  itself and its view (position, normal, vertex colour, tint, where it is
  on the screen, the camera, the sun). Textures and parameters are named as the compiler names
  them (`g_tColour`, `g_flTiling`, `g_vTint_Colour`, `g_bFogEnabled`; two
  textures of one name numbered in the order their nodes are reached), so
  a material's own values for them are found. A graph with a node that
  isn't translated is refused, and says which. A material that sets none
  of the textures its graph reads is said too (`graph::unmatched`): it is
  drawn with the graph's defaults, often plain white, and the cause is a
  package compiled from an older graph than the one beside it (the sky
  dome of Facepunch's `sky` package is one).
- **Lit** (`graph.wgsl`). The material (colour, emission, opacity, a
  tangent-space normal, roughness, metalness, occlusion) goes to the same
  `light()` complex's does. Opaque, alpha-tested (`Masked`) and
  translucent graphs, lit and unlit; a graph that moves its vertices
  (`PositionOffset`) moves them in a vertex stage of its own. s&box's
  helpers are ported beside it: `procedural.hlsl`'s noises, the editor's
  triplanar sampling and blend modes, `normal.hlsl`.
- **Drawn** (`render/mod.rs`). A material whose shader has a graph beside
  it (`shaders/x.shdrgrph` for `shaders/x.shader`, in the project's
  folders) gets the graph's pipeline, made the first time one is read:
  up to 32 parameters and 16 textures, a sampler that wraps and one that
  doesn't. Checked as wgpu will check it first (naga), so a graph that
  translates into nonsense is drawn as complex and said, not a panic.
  `ENGINE2_GRAPHS=0` turns it off; `ENGINE2_RENDER_TIME` holds the time
  a graph reads still.

```sh
cargo test --release -p engine2 graph
ENGINE2_SAMPLE_GRAPHS=../grubs cargo test --release -p engine2 a_games_graphs -- --nocapture
ENGINE2_CONTENT=../content-grubs:../grubs/Assets cargo run --release -p render -- ball materials/environment/sand_a.vmat sand.png
ENGINE2_CONTENT=../content-grubs cargo run --release -p render -- material particles/fire/fire_01.vmat
```

Measured on Grubs (its repository's 13 graphs, 430 nodes of 43 kinds):
all 13 translate into WGSL that naga takes, and each names its textures
and its parameters exactly as s&box's own compiler named them in the
`.shader` it wrote beside the graph (the test reads both). Of the 142
materials in Grubs' published package, 23 are on those shaders. On a ball
(`render ball`), with the graphs off and on: its sand and its rocks go
from grey to their own layered colours, its teleport from a grey ball to
rings of light with gaps between, its fire to flames with the ball cut
away between them, and the magic missile's ball is pushed out of round by
its graph's vertex offset.

And on everyone's (`ENGINE2_GRAPH_SURVEY`, a test that counts and fails
nothing): GitHub's search finds 276 shader graphs in public repositories,
270 of them fetched, from 76 repositories. 202 translate into WGSL naga
takes, and none translates into WGSL it refuses. For 65 of the 76, every
graph translates. 51 of the 68 that don't are one repository's, an editor
extension showing off the nodes it adds (Shader Graph Extras: 1 of its 52
translates); without it, 201 of 218. What stops the rest, most common
first: subgraphs (16), post-process graphs (8), cube textures (4), the
scene's colour behind the surface (3), and nodes extensions add.

In the game (Grubs hosted and joined headless, `tools/grubs/ShimWatch.cs`
saving the scene's camera every ten seconds): the player's renderer
translates `gr_foreground_scorch` (11 textures, 9 parameters),
`gr_foreground` (5, 7) and `gr_skydome` (2, 3) as their materials are
first read, and the match's terrain, which Grubs builds and carves at
runtime, is drawn in its sand with the shells in it, against its dark
rock, where it was flat before.

What isn't there: nobody has put a frame beside s&box's own of the same
graph, so "as its compiler compiles it" is the code read, not a picture
compared. A value a game sets on a material from code (`Material.Set` with a
number, a vector or a colour: Grubs fills its weapon's charge gauge so)
reaches the graph's parameter of that name, whatever its case, by the
material's name: a copy of a material shares its name, so shares what's
set on it. What a game sets on one object (`renderer.Attributes.Set`: a parameter
or a texture the graph marks as an attribute, or any parameter by its
full name) is that object's alone: its graph materials get a group of
their own with those over the material's, made again when what it was
given, or a texture among it, changes. Grubs tells each chunk of its
terrain where it's scorched so (a texture its SDF library writes, and
how to read it). Measured in the game: an explosion under a grub
(`tools/grubs/ShimWatch.cs`) carves its crater on the server and the
player, and the player's view has the crater ringed in scorched rock
where the sand was. A second
set of texture coordinates reads as the first; mirrored addressing wraps;
the sun's shadow of a graph that moves its vertices is cast from where
they were. Subgraphs, cube textures, the scene's colour and depth, screen
positions and post-process graphs aren't translated. A shader written by
hand (Grubs' `new_water`, `simple_water`, `triplanar`) is still drawn as
complex.

## The default player: a stand-in

`engine2/src/standin.rs`. s&box's player (Citizen: its model, its
animations, its animation graph, its clothing) comes only with Facepunch's
closed download, under their EULA, and isn't read here. A game built on
s&box's `PlayerController` or `CitizenAnimationHelper` asks for it by name
all the same, and until now got a model with no bones: a player with no
body, no walk and no footsteps. Now those names are answered by a figure
of our own, made in code and copied from nothing:

- **What it answers.** A model asked for under `models/citizen/` or
  `models/citizen_human/` whose file isn't there (`PlayerController` loads
  `models/citizen_human/human.vmdl`; Sandbox's player
  `citizen_human_male.vmdl`), and a graph asked for there. A game that
  ships its own model at one of those paths gets its own:
  the stand-in answers only after the read fails. `ENGINE2_STANDIN=0`
  turns it off.
- **The model.** A jointed mannequin of 25 ellipsoids on 22 bones, 70
  units tall, its eyes at 64 (where s&box's player looks from). Its bones
  carry the names games ask for by name (`pelvis`, `head`, `hand_L`,
  `hand_R`... measured in sbox-public's and Sandbox's C#), its attachments
  too (`eyes`, `hand_R`, `foot_L`...), with 15 capsule hitboxes (one
  tagged `head`) and three plain materials (`materials/standin/*.vmat`,
  made, not read). One mesh group, no collision of its own (a
  `PlayerController` has its own capsule), no clothing: `Dresser` finds
  nothing to dress it in, and it's drawn bare.
- **Its animations.** Computed from a gait, none recorded: standing,
  walking and running in four directions, crouched and crouch-walking, in
  the air, seated, swimming, eight ways to hold something, and bending to
  look up and down. Every gait's cycle is 0.72 s, so they blend in step;
  each fires `AE_FOOTSTEP` as a foot lands (`Foot`, `attachment`,
  `volume`, as `SceneModel.OnAnimationEvent` reads them).
- **Its graph.** The 41 parameters `CitizenAnimationHelper` and
  `PlayerController` set, with their kinds and options (`holdtype`'s nine,
  `move_style`'s three...), on the nodes animgraph.rs already runs: a 2D
  blend of the gaits on `move_x`/`move_y`, a blend to the crouched ones on
  `duck`, a state machine for the ground, the air (`b_grounded`,
  `b_noclip`), a seat (`b_sit`) and water (`b_swim`), a selector on
  `holdtype` masked to the chest and arms, and `aim_body_pitch` added over
  it. Not answered yet: the look-at vectors (`aim_eyes`, `aim_head`,
  `aim_body`), IK targets, `sit`'s poses, `special_movement_states`,
  hit reactions, `scale_height`, `voice`. They're taken and do nothing.

What it takes from Citizen is names only: paths, parameter names and
options, bone and attachment names, the interface a game compiles
against, as the slot table is. Its shape, its motion and its look are its
own. Whether that's enough to ship it to players is a lawyer's read, not
this file's.

```sh
cargo test --release -p engine2 standin
cargo run --release -p render -- standin standin.png 35 12 512 walk_n 0.25
```

Measured (`cargo test`): its graph run as animation.rs runs it stands
with its feet on the ground, walks with its feet passing each other and a
footstep event each time one lands, crouches 12 units lower with its feet
still on the ground, tucks its legs off the ground and stands again on
landing; a pistol brings its right hand out in front at chest height
without moving its feet, and aiming down and up bends it.

Measured in Sandbox (`tools/sandbox/ShimWatch.cs`'s `Body`, a headless
player in third person, driven by `WishVelocity`): the model Sandbox's
player asks for (`models/citizen_human/citizen_human_male.vmdl`) is the
stand-in's (`22 bones, hand_R True, eyes 64.0 up, hitboxes 15`); Sandbox
sets its `holdtype` to 8 (the physgun) and its hands come up; told to
walk it goes at 110 with `move_x 110`, told to run at 320 with `move_x
320`, its head bobbing between 52 and 59 up as it does, and 62 footsteps
reach the game's `OnFootstepEvent` in 19 s of walking and running (while
two gaits blend, each fires its own, so more than two a cycle then);
stopped, it stands. The scene's camera, behind it, draws it.

Names a game asks a model or a graph for that it doesn't have are said
once each in the trace (`asked: <whose>: bone|parameter|sequence <name>:
none`): what the stand-in would still have to answer for that game.
Sandbox's zoo, hosted and joined as above, asks for none.

## What a player hears

`engine2/src/sound.rs`, and what of `audio.rs` s&box still asks for. s&box
mixes in C# (`Sandbox.Audio`), and native has the ends of it:

- **The sound card** (`AudioNative`), through SDL3, which s&box's client has
  for its window: stereo at 44.1 kHz, managed keeping a little ahead and asked
  for more (`OnDemand`) when the card runs short. `ENGINE2_AUDIO_DEVICE=none`
  for no card. `ENGINE2_AUDIO_CAPTURE` names a WAV file for what's played,
  with a card or without. A dedicated server opens nothing.
- **Files** (`AudioRead`): a compiled sound (`.vsnd_c`), or, where a project
  has only its source, that: MP3 and Ogg as they are, WAV as 16-bit samples,
  with its `.meta`'s loop, gain and mono. Nothing has to be compiled first.
- **Decoders** (`AudioDecoder`), in pure Rust: MP3 (nanomp3), Ogg Vorbis
  (lewton) and Opus (unsafe-libopus), a mixer's block at a time, from anywhere
  in them. Games' own decoding (`SoundFile.FromMp3`, `FromOgg`, Opus packets)
  uses the same.
- **Voices** (`VoiceGlue`): a microphone through SDL3, and Opus both ways.
- **What's in its way** (`muffle.rs`): s&box traces the walls between a sound
  and the ear, and the ways round them, and says how much of the lows, middles
  and highs comes through; this takes off the rest, gliding a quarter of the
  way each block as Steam Audio does. What's sent to a room's reverb goes
  through the same. A wall is as thick to it as it is: past half a metre or so
  of solid nothing comes through, by s&box's own count.
- **Where it comes from** (`audio.rs`): a sound's direction as managed's own
  fallback pans it (`snd_steamaudio 0`), where Steam Audio has an HRTF. A DSP
  preset (Valve's, not open) lets the sound through as it is.
- **Rooms** (`reverb.rs`): s&box traces rays about each sound and works out
  how long its room rings, low, middle and high, and how much of the sound to
  send; this rings that long, no louder or quieter of itself, each ear its
  own. Sixteen delays fed back into each other (a feedback delay network), 45
  us a room for each block of 11.6 ms.

Checked:

- a match of Grubs, played in a window with no card, its mix captured for
  three minutes: its beach's ambience is there at the level its settings give
  it, with nothing dropped (140 seconds of it on in 140), and a jump sounds
  when space is pressed
- from C#, with SDL writing to a file in a card's place: s&box's own test of
  how far ahead it's filled, a sound played through its mixer arriving whole,
  and a tone from a microphone through Opus and back
- three claps in a game, its rooms measured by s&box's own rays: in the open,
  nothing after; in a sealed room of 10 by 7.5 by 3 m and a hall of 38 by 25
  by 10, an echo 14 dB under the clap, as s&box's mixer means it to be, that
  rings 0.80 s and 2.4 s in the lows and 0.61 and 1.56 in the highs, where the
  rooms' sizes and walls say 0.76, 2.6, 0.56 and 1.59. By itself
  (`cargo test`), five rooms' decays within a tenth and its level within 0.6 dB
- noise in the same game through a thin wall: 15.0, 19.5 and 22.8 dB down at
  400, 2,500 and 8,000 Hz, which is what s&box's table has for it. By itself, ten
  walls and corners within half a dB in each band, no click as one comes or
  goes, and a sound with nothing in its way untouched to the bit
- seeking to the sample in MP3 and Vorbis, near it in Opus (it has to
  settle), Vorbis files of several streams, and what isn't what it says
  refused (`cargo test`)
- 19 MP3s s&box compiled: each as long, to the sample, as it says

Not known, or not there: how the reverb sounds beside s&box's own, which isn't
open (its lengths and levels are s&box's, its texture is ours); it hasn't been heard on a real card since s&box took
its mixing into C#; no Opus sound s&box compiled was found, so how its seek
table counts the encoder's lead-in is a guess; FLAC sources aren't read, nor
`trimSilence` and `normalize`; lip sync and videos' sound aren't answered.
Core's own sounds (footsteps, impacts) come only with Facepunch's closed
download, and are not found.

## Reproduce

On a fresh Linux machine with Rust, `tools/setup.sh` does all of the
first block below: the .NET SDK if there's none, the checkout beside this
one (`../sbox-public`), patched, its interop generated, the server built,
the natives and reference assemblies in place.
The locked dependencies want a recent Rust: 1.85 is too old, 1.97.1 builds
them (`RUSTUP_TOOLCHAIN` chooses one without changing the default).
Building on Linux wants ALSA's headers for the client's sound card
(`apt-get install libasound2-dev`); a windowed client wants xkbcommon's X11
library and a Vulkan driver at run time (`apt-get install
libxkbcommon-x11-0 mesa-vulkan-drivers`: without the first, its window's
thread panics). `setup.sh` says which are missing.
Where Microsoft's download host is out of reach, a distribution's SDK does
(`apt-get install dotnet-sdk-11.0`, where it has one): `setup.sh` takes the
`dotnet` on the path.

```sh
sh tools/setup.sh
SBOX=../sbox-public sh spike.sh 90 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj
```

A client that draws wants its shaders and the engine's materials compiled
too, some minutes of every core, once: `sh tools/client.sh`. Then, against a
server hosting the same game: `./sbox-server +shimclient 127.0.0.1:27015
+shimwindow +instanceid 2`. A headless player (`+shimclient` without
`+shimwindow`) doesn't.

A checkout from before, with the old patch in it, is in the new commit's
way: `setup.sh` stops and says so.

By hand:

```sh
# .NET 11 SDK and Rust
git clone https://github.com/Facepunch/sbox-public && cd sbox-public
git checkout $(cat ../engine-shim/SBOX_PUBLIC_COMMIT)
git apply ../engine-shim/sbox-public.patch     # below
# the interop files: Facepunch's generator, run once (gen/ needs them)
#   see "Generating the interop" below
DOTNET_ROOT=~/.dotnet dotnet build engine/Launcher/SboxServer/Sbox-Server.csproj -c Release -p:ApplicationIcon=
# SkiaSharp and HarfBuzz's Linux natives (MIT, NuGet's *.NativeAssets.Linux)
#   into game/bin/linuxsteamrt64/ and game/bin/managed/; SDL3 (zlib, NuGet's
#   SDL3-CS.Linux) into the first
# the .NET runtime where the launcher looks for it: game/bin/dotnet
# .NET's reference assemblies (MIT, the SDK's packs/Microsoft.NETCore.App.Ref/
#   <version>/ref/net11.0/*.dll) into engine/Sandbox.Compiling/EmbeddedRefs/
#   before the build: the engine's C# compiler embeds them
cd ../engine-shim
sh tools/compile.sh ../sbox-public/game/samples/sweeper      # its scene as engine2 reads it
SBOX=../sbox-public sh spike.sh 90 +shimgame $PWD/../sbox-public/game/samples/sweeper/.sbproj
```

`spike.sh` regenerates `engine2/src/slots.rs` (`gen/`), builds, installs
`libengine2.so`, boots the server and prints where it stopped and the
slots it called first (`target/spike/trace.txt`, `server.log`).

**Generating the interop.** InteropGen is a library. A five-line console
project that references `engine/Tools/InteropGen/InteropGen.csproj` and
calls `Facepunch.InteropGen.Program.ProcessManifest("engine", false)` from
the checkout's root writes `engine/Sandbox.Engine/Interop.Engine.cs` and
the C++ under `src/`. The folders the `.def` files name for C++ must exist
first.

**sbox-public.patch** changes a few things locally, none shipped:

- `System.Speech` comes from NuGet, not the Windows DLL their setup downloads.
- The server's launcher prints every managed log line to stdout (and says
  whether it is a dedicated server), and runs `+shimgame <project.sbproj>`
  through the `game` command 30 frames in. The engine runs `+game` itself,
  but only as a package to download from sbox.game; a local project goes
  through the command. A path there is the server's: give it absolute.
- `+shimhost` runs `host` once the game and its scene have loaded: it
  opens the lobby, as a networked game's `NetworkHelper` does for itself.
- `+shimclient <address>` boots the same launcher as a headless player (a
  game app, not a dedicated server) and runs `connect <address>`.
  `+shimclient best` joins the busiest server on its list
  (`ENGINE2_SERVER_LIST`) that has room and no password.
- `+shimrun <command>` runs a console command on that player before it
  connects (the server browser's `servers`, say).
- `+shimwindow` makes that player a game with a window, as s&box's client
  is (no console app). Its splash goes when there is no menu to wait for.
  An app that fails to start prints where.
- A dedicated server running a local project counts as a developer host
  (`NetworkSystem.IsDeveloperHost`). It already sends such a game's code
  to its players (`GameInstanceDll`'s code archives), but told them it was
  no developer host, so they looked for a published package and failed.
  And a player joining one looks for no published package: a local project
  that shares its ident with a published game (Facepunch's own Sandbox)
  would send its players to download the published one, through Steam's
  workshop.
- A map's entities (its spawn points, soundscapes, static props, the
  generic map objects) stay out of the snapshot, as its lights already
  do: every player builds them from the map's pak, so a player who also
  got the server's had each twice (380 spawn points to the server's 190),
  the copy from the snapshot without the scene objects a map object makes
  for itself. Measured: a player of Sandbox on flatgrass has 190, and one
  map object, as the server does.
  These are fixes upstream could take.
- One line of the screen-space shadows' shader (`(void)pixel_xy;`, which
  does nothing) goes: Slang's own releases (2026.5.2 and 2026.12, tried)
  stop at it.

`tools/compile.sh` copies a project's scenes and prefabs to their `_c`
names, which is all a JSON resource needs here. A GameResource s&box
compiled (a package's sounds, clothing and prefabs from sbox.game) is a
resource container, read for its `DATA` block, the same JSON; its other
blocks are found by name for managed (a GameResource's binary blob). Models, materials and
textures are Source 2's binary formats and wait for the assets step.

No EULA binary is used: the checkout's `game/bin` holds only text files,
and Facepunch's artifact download (`Setup.sh`) is never run.

## Layout

| | |
| --- | --- |
| `gen/` | C#: writes `engine2/src/slots.rs` (the stubs, the creates, the remembered properties) from the managed interop (the slot order) and the built `Sandbox.Engine.dll` by reflection (every argument and return type, every struct's layout, its size asserted against the managed `sizeof` that Facepunch's C++ checks) |
| `engine2/src/lib.rs` | `igen_engine`: fills the table |
| `engine2/src/slots.rs` | generated: 3,578 typed slots, 81 struct layouts, the names |
| `engine2/src/state.rs` | the properties native objects remember, set by one slot and read by another |
| `engine2/src/impls.rs` | the slots written by hand; a `pub unsafe fn` named as a slot replaces its stub |
| `engine2/src/handles.rs` | handle objects: made, registered with managed, found by pointer, freed |
| `engine2/src/physics.rs` | physics on Rapier: worlds, bodies, shapes, the step and what touched, collision rules, traces and queries |
| `engine2/src/surfaces.rs` | surfaces: what shapes are made of, by index and by name, and what each does to them |
| `engine2/src/physics/joints.rs` | joints: s&box's nine kinds as Rapier's generic joint, and when they break |
| `engine2/src/animgraph.rs` | animation graphs (the first kind, `.vanmgrph`): read from their KV3, and run per scene object |
| `engine2/src/anim2/` | AnimGraph 2: skeletons, clips and graphs, built by managed (`builder.rs`) or read (`res.rs`, `def.rs`), and run (`run.rs`, `track.rs`, `ik.rs`) |
| `engine2/src/models.rs` | models, built at runtime or read from their files: their bodies, hulls and meshes, the physics container managed reads back, polygon triangulation; what a builder is given (bones, attachments, mesh groups, hitboxes) as a file's model |
| `engine2/src/gpu.rs` | the render device as data: render attributes, GPU buffers, textures managed makes and samplers, bindless indices, scene views and managed layers, render contexts that record draws |
| `engine2/src/render/ui.rs`, `ui.wgsl` | the UI: s&box's batched UI box shader ported to WGSL, its draws split where their images outgrow a draw's bindings |
| `engine2/src/window.rs` | a client's window: SDL3's windows and events on winit, its swap chain a wgpu surface the main camera draws to |
| `engine2/src/sound.rs` | sound: the card and microphone (SDL3), sounds' files, decoders, voices' Opus |
| `engine2/src/muffle.rs` | what walls, corners, air and distance take of a sound, in three bands |
| `engine2/src/reverb.rs` | a room's reverb: how long it rings in three bands |
| `engine2/src/audio.rs` | WAV files, where a sound comes from, and the device, sounds and mixers of s&box before it mixed all in C# (unused now) |
| `engine2/src/rendermesh.rs` | meshes made at runtime: MeshGlue's render meshes, their vertex and index buffers, managed's vertex layouts |
| `engine2/src/assets/` | compiled Source 2 resources: the container (`resource.rs`), binary KeyValues 3 (`kv3.rs`) and as text (`kv3text.rs`), models (`model.rs`) and their animations (`anim.rs`), meshes' buffers (`mesh.rs`), textures (`texture.rs`), materials (`material.rs`), paks (`vpk.rs`), entity lumps (`entities.rs`) |
| `engine2/src/render/` | what a client draws, begun: models on wgpu, with our own `complex` and `blendable` shaders (`shader.wgsl`) |
| `engine2/src/sprites.rs`, `render/sprites.rs`, `sprites.wgsl` | sprite batches (particles): their compute shaders run on the CPU, their draw read back in order and drawn as s&box's `sprite_ps` |
| `engine2/src/lines.rs`, `render/lines.rs`, `lines.wgsl` | lines (beams, trails): `line_cs` run on the CPU, their triangles drawn as s&box's `line.shader` |
| `engine2/src/camera.rs` | cameras managed asks for pixels: their worlds, what's shown, the view drawn into managed's bitmap |
| `render/` | the renderer from the command line: a model, or a map from its pak, drawn into a PNG |
| `engine2/src/fs.rs` | the engine's file system: the files managed links, its project folders (case blind, as managed names them), the game's own, mounted paks |
| `engine2/src/world.rs` | maps: worlds from a map's pak, their folder and entity lumps |
| `engine2/src/net.rs` | connections: Glue.Networking's sockets, poll groups and messages over QUIC (WebTransport) |
| `engine2/src/steam.rs` | Steam's part without Steam: logon, identity, sign-in tickets, the callbacks managed waits on |
| `engine2/src/relay.rs`, `src/bin/relay.rs` | the relay: servers register by identity, players dial them through it |
| `engine2/src/elo.rs` | the store's side of a server: the shard-list row, `status.json`, copies checked at join and on a sweep |
| `engine2/src/serverlist.rs` | the server browser: `CServerList` answered from shard lists, and identities to addresses |
| `engine2/src/siwe.rs` | Sign-In With Ethereum, checked: the signer recovered, the message's fields read |
| `engine2/src/elo_overlay.rs` | the Elo Pros launcher's client, vendored as its SDK asks (elo-pros-launcher `sdk/rust/elo_overlay.rs`) |
| `engine2/src/trace.rs` | which slots are called, in order, and how often |
| `spike.sh` | one turn of the loop |
| `tools/setup.sh` | a fresh machine made ready for the loop: sbox-public checked out, patched, generated, built |
| `tools/compile.sh` | a project's JSON resources (scenes, prefabs) as compiled resources |
| `tools/physdrop.sh`, `tools/physdrop/` | Sweeper's physics cubes with a watcher that logs what physics does |
| `tools/jointrig.sh`, `tools/jointrig/` | five rigs of s&box's joint components, and what each does |
| `tools/map.sh` | a map package's paks from sbox.game, into a project |
| `tools/package.sh` | a package's files from sbox.game, at their game paths, for development (never committed) |
| `tools/surfacerig.sh`, `tools/surfacerig/` | balls and boxes of core's surfaces, and how they bounce, slide, weigh and trace |
| `tools/client.sh` | what a client that draws needs: meshoptimizer, Slang, the engine's shaders and content compiled |
| `tools/content/` | compiles materials (s&box's own open `MaterialCompile`), the textures their shaders make of their images, models of mesh files (FBX and OBJ through ufbx, DMX) or primitives, and AnimGraph 2's skeletons and clips from FBX |
| `tools/graphs/` | compiles animation graphs (`.ag`) with s&box's own compiler, built out of its editor's source, running on engine2 |
| `tools/play.sh` | Sandbox hosted here and joined in a window: play it |
| `tools/build.sh` | a game as a player installs it: one folder with the runtime, the engine and the game, and its `host` and `play` (Linux, or Windows cross-compiled) |
| `tools/depot.py` | a build as the Elo Pros launcher installs it: its depot and manifest, and the files to serve |
| `tools/publish.sh` | builds staged as the Elo Pros origin serves them: depots, the pointer that makes them live, the manifest |
| `deploy/` | a game's server on the game box: `install-server.sh`, its systemd unit and settings, nginx's status locations, the certificate hook |
| `tools/grubs.sh`, `tools/grubs/` | Ape Tavern's Grubs made ready to host here, and a watcher that starts its match |
| `engine2/src/assets/shadergraph.rs`, `render/graph.rs`, `render/graph.wgsl` | a game's shader graphs: translated to WGSL as s&box's own compiler reads them, and lit as complex is |
| `engine2/src/standin.rs` | the default player's stand-in: a model, its animations and its graph, made in code, answering the names games ask Citizen for |
| `tools/sandbox.sh`, `tools/sandbox/` | Facepunch's Sandbox, made ready to host here, and a watcher of its world |

## Next

1. **A server that runs a game.** Facepunch's Sandbox hosts on its own map
   and is joined (above), and models run their animation graphs. What's
   left is fidelity: IK, root motion, animation events.
2. **Steam's part.** Connections, a server's logon, the Elo Pros sign-in,
   the shard list, the server browser and the relay are ours now, and a
   player finds a server and joins (above). Next: Steam's lobbies, the
   player-hosted kind (`SteamLobbySocket`, through `steam_api64` itself). A relay run for others wants a price, as the stream relay's
   credits do (scry-forge `meter/relay.py`).
3. **Assets.** Models (collision, bones, hitboxes, sequences, key
   values, animation graphs), surfaces and maps are read (above).
   A client reads materials and textures too, and a game's own shaders
   where they were made as graphs (above); one written by hand it
   doesn't (below).
4. **A client.** It draws with a renderer of our own, on wgpu
   (`engine2/src/render/`): models skinned and posed, maps lit as they were
   baked, the sky, the sun's shadows, the HUD and the UI, in a window, with
   input and sound (above). What's left: particles, decals, shadows from
   local lights on what moves, a game's hand-written shaders (its graphs
   are translated; s&box's UI and HUD shaders are ported to WGSL by
   hand), the UI's `border-shape` paths,
   world panels, reverb; and a frame's cost in a crowd of props on a real
   GPU (above: flatgrass standing still).
5. **The browser**, after the desktop builds. A game is built for the web
   ahead of time and served as any web game is: its C# compiled with the
   engine to WebAssembly before it ships (no compiler in the page, no
   hotload), its shaders translated and its textures converted then.
   .NET and Rust both build to WebAssembly, the transport
   is already WebTransport, and physics and the asset readers are pure
   Rust. The seam is the hard part: .NET's browser runtime is built with
   Emscripten and links its natives in statically, so `engine2` would have
   to build for `wasm32-unknown-emscripten`, where wgpu 25 has only WebGL
   (no WebGPU: the renderer uses storage buffers) and winit has no backend.
   Then threads (SharedArrayBuffer), a frame loop the browser drives
   instead of one that blocks, files fetched instead of read, and a 2 GB
   heap. Expect a large download.
   Materials, textures and shaders only matter to a client.
4. **A client.** It plays, in a window (above): models, maps lit as they
   were baked, the UI and HUD, sprites, lines, sound and input, drawn on
   wgpu from what s&box's public shaders say, a game's shader graphs
   translated. Next: decals, local lights' shadows, a game's subgraphs.
5. **The browser.** .NET and Rust both build to WebAssembly. Expect a large
   download.

## Open questions

- **Licences beyond the code.** The C# and `.def` files are MIT. Facepunch's
  player models and clothing (Citizen) are under their EULA, as are assets
  a game pulls from sbox.game's library. The stand-in (above) answers
  Citizen's names with a figure of our own; a lawyer reads that before a
  build with it goes to players. A game runs here only with assets
  its creator owns, and only with that creator's opt-in.
  `Facepunch.ActionGraphs` (NuGet) declares no licence; ask before bundling it.
- **The creator's own terms** with Facepunch decide where their game may
  run; read them for each game.
- **A game's shaders.** On a desktop s&box's own renderer draws now, and
  compiles them with Slang, which is open. In a browser it's still ours, on wgpu
  (Vulkan, Metal, DX12; WebGPU in a browser), not Bevy or Godot. What's
  open is a game's own shaders: s&box compiles them with the closed
  `vfx_vulkan`, and so far each one drawn here is ported to WGSL by hand.
  A graph-made shader is translated now (above: every one of Grubs' 13).
  What's open is the shader written by hand: ported to WGSL one at a
  time, as s&box's own are, or through a translator (DXC to SPIR-V to
  naga is the thing to try), or a game that brings its own as WGSL.
- **The renderer.** The client draws with wgpu directly (`render/`), each
  of s&box's public shaders ported as it's met, not on Bevy or Godot.
  Bevy (Rust, MIT/Apache, wasm) would fit a Rust `engine2`; Godot (MIT)
  brings an editor, Jolt physics and C#. Whether to move onto either is
  still open.
- **The name.** s&box is Facepunch's; nothing we ship uses it as ours.

## Licence

MIT (`LICENSE`). The `.def` files, the generated interop and the slot names
are Facepunch Studios', under the MIT licence; `NOTICE` lists those and
everything else here that is made from someone else's work, with the notice
each came with. A build made by `tools/build.sh` carries both files.
