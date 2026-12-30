#!/bin/sh
# What a client needs past tools/setup.sh to draw: s&box draws itself now
# (Borealis, its C# renderer over Vulkan, MIT), with two open native
# libraries and its shaders compiled. None of it is Facepunch's download:
# - meshopt (MIT), built from the source engine2's own dependency carries
# - Slang (Apache 2.0 with LLVM's exception), the shader compiler, from the
#   Slang project's slangpy on PyPI
# - the engine's shaders (MIT, game/core/shaders), compiled here by s&box's
#   ShaderCompiler. That takes some minutes of every core, once: only what
#   changed is compiled again
# - the engine's and Citizen's materials and simple models (MIT, game/core and
#   game/addons/citizen), compiled by tools/content, which reads mesh files
#   with ufbx (MIT, its source from crates.io). s&box's repository has no
#   images and no mesh files, so its materials are plain colours.
# A game's own content, its models of mesh files too, and its shaders:
#   dotnet tools/content/bin/Release/net11.0/shimcontent.dll <sbox-public> <game>/Assets .
#   dotnet tools/graphs/bin/Release/net11.0/shimgraph.dll <sbox-public> <game>/Assets .
#   (cd <sbox-public>/game && ./bin/managed/ShaderCompiler -slang -assets <game>/Assets)
# (tools/graphs: animation graphs, by s&box's own compiler for them, MIT.)
# Run after tools/setup.sh, from the repository's root. Wants a C++ compiler,
# python3 and unzip.
#   sh tools/client.sh [sbox-public dir]
set -e
ROOT=$(pwd)
SBOX=$(cd "${1:-$ROOT/../sbox-public}" && pwd)
SLANGPY=0.43.1
UFBX=0.11.8
[ -z "$DOTNET_ROOT" ] && [ ! -x "$HOME/.dotnet/dotnet" ] && command -v dotnet >/dev/null && DOTNET_ROOT=$(dirname "$(readlink -f "$(command -v dotnet)")")
export DOTNET_ROOT=${DOTNET_ROOT:-$HOME/.dotnet} PATH=$HOME/.dotnet:$PATH
natives=$SBOX/game/bin/linuxsteamrt64
[ -d "$natives" ] || { echo "client: no $natives; run tools/setup.sh first" >&2; exit 2; }

cargo fetch -q
src=$(cargo metadata --format-version 1 | python3 -c 'import json,sys,os
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "meshopt"))')/vendor/src
c++ -O2 -DNDEBUG -fPIC -shared -std=c++11 -o "$natives/libmeshopt.so" "$src"/*.cpp

if [ ! -e "$natives/libslang.so" ]; then
	t=$(mktemp -d)
	url=$(curl -sSf "https://pypi.org/pypi/slangpy/$SLANGPY/json" | python3 -c 'import json,sys
print(next(u["url"] for u in json.load(sys.stdin)["urls"] if "cp312-manylinux" in u["filename"] and "x86_64" in u["filename"]))')
	curl -sSfL "$url" -o "$t/w.zip"
	(cd "$t" && unzip -q w.zip 'slangpy/libslang*')
	cp "$t"/slangpy/libslang* "$natives/"
	rm -rf "$t"
	(cd "$natives" && ln -sf "$(ls libslang-compiler.so.* | tail -n 1)" libslang.so)
fi

dotnet build "$SBOX/engine/Tools/ShaderCompiler/ShaderCompiler.csproj" -c Release -v q -p:ApplicationIcon=
(cd "$SBOX/game" && ./bin/managed/ShaderCompiler -slang)
# what it can't make (its mesh file isn't there, a sky's cubemap) it lists
dotnet build "$ROOT/tools/content" -c Release -v q -p:Sbox="$SBOX"
# the graph compiler builds graphs through the engine, so it wants ours there (spike.sh puts it there each run)
cargo build --release -q -p engine2 --lib
cp target/release/libengine2.so "$natives/"
dotnet build "$ROOT/tools/graphs" -c Release -v q -p:Sbox="$SBOX"
tool=$ROOT/tools/content/bin/Release/net11.0
if [ ! -e "$tool/libshimmesh.so" ] || [ "$ROOT/tools/content/mesh.c" -nt "$tool/libshimmesh.so" ]; then
	t=$(mktemp -d)
	curl -sSfL "https://static.crates.io/crates/ufbx/ufbx-$UFBX.crate" | tar xz -C "$t"
	cc -O2 -shared -fPIC -I"$t/ufbx-$UFBX/ufbx" -o "$tool/libshimmesh.so" "$ROOT/tools/content/mesh.c" "$t/ufbx-$UFBX/ufbx/ufbx.c" -lm
	rm -rf "$t"
fi
for root in "$SBOX/game/core" "$SBOX/game/addons/citizen/Assets"; do
	dotnet "$tool/shimcontent.dll" "$SBOX" "$root" . | tail -n 1
done
echo "client: ready"
