#!/bin/sh
# Ape Tavern's Grubs (github.com/apetavern/grubs, MIT) made ready to host
# here: its two asset folders made one, and its two of code (Assets/ and
# assets/ are one folder on Windows, two on Linux), its content compiled from
# its own sources (tools/client.sh first), its JSON resources too, and
# tools/grubs/ShimWatch.cs in its startup scene, which starts a match once
# a player has joined (a dedicated server is the host, so no player sees
# START) and says what the match does.
#   git clone https://github.com/apetavern/grubs ../grubs
#   SBOX=../sbox-public sh tools/grubs.sh ../grubs
#   SBOX=../sbox-public sh spike.sh 600 +shimgame $PWD/../grubs/.sbproj +shimhost
# Given a folder too (sh tools/grubs.sh ../grubs ../content-grubs), its content
# is fetched there from its package on sbox.game instead (its creator's, under
# their terms, never committed here), and ENGINE2_CONTENT says where to look.
# SHIMWATCH=0 leaves the watcher out: the lobby waits for a host.
set -e
dir=${1:?a Grubs checkout}; content=$2
here=$(cd "$(dirname "$0")" && pwd)
watch=${SHIMWATCH:-1}
for two in "assets Assets" "code Code"; do
	set -- $two
	[ -d "$dir/$1" ] && cp -R -n "$dir/$1/." "$dir/$2/" 2>/dev/null
done
if [ -z "$content" ]; then
	sbox=$(cd "${SBOX:-$here/../../sbox-public}" && pwd); assets=$(cd "$dir/Assets" && pwd)
	dotnet "$here/content/bin/Release/net11.0/shimcontent.dll" "$sbox" "$assets" . | grep -v 'default colour instead' || true
	ENGINE2_TRACE=/dev/null dotnet "$here/graphs/bin/Release/net11.0/shimgraph.dll" "$sbox" "$assets" . | tail -n 1
	(cd "$sbox/game" && ./bin/managed/ShaderCompiler -slang -assets "$assets" | tail -n 1)
elif [ ! -d "$content/models" ]; then
	sh "$here/package.sh" apetavern.grubs "$content" '(_c|\.vpk)$'
	sh "$here/package.sh" apetavern.gr_beach "$content" '(_c|\.vpk)$'
fi
if [ "$watch" = 1 ]; then cp "$here/grubs/ShimWatch.cs" "$dir/Code/ShimWatch.cs"; else rm -f "$dir/Code/ShimWatch.cs"; fi
python3 - "$dir/Assets/scenes/beach.scene" "$watch" <<'PY'
import json, sys, uuid
path, watch = sys.argv[1], sys.argv[2] == "1"
d = json.load(open(path))
has = any(g.get("Name") == "ShimWatch" for g in d["GameObjects"])
if watch and not has:
    d["GameObjects"].append({"__guid": str(uuid.uuid4()), "Flags": 0, "Name": "ShimWatch", "Enabled": True,
                             "Components": [{"__type": "ShimWatch", "__guid": str(uuid.uuid4())}]})
elif not watch and has:
    d["GameObjects"] = [g for g in d["GameObjects"] if g.get("Name") != "ShimWatch"]
json.dump(d, open(path, "w"), indent=2)
PY
sh "$here/compile.sh" "$dir" scene prefab geq sound sdflayer vpcf
