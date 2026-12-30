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
# - the engine's materials and simple models (MIT, game/core), compiled by
#   tools/content. s&box's repository has no images, so they're plain colours.
#   For a game's own: dotnet run --project tools/content -c Release
#   -p:Sbox=<sbox-public> -- <sbox-public> <game>/Assets .
# Run after tools/setup.sh, from the repository's root. Wants a C++ compiler,
# python3 and unzip.
#   sh tools/client.sh [sbox-public dir]
set -e
ROOT=$(pwd)
SBOX=$(cd "${1:-$ROOT/../sbox-public}" && pwd)
SLANGPY=0.43.1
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
# what it can't make yet (models of mesh files, a sky's cubemap) it lists
dotnet build "$ROOT/tools/content" -c Release -v q -p:Sbox="$SBOX"
dotnet "$ROOT/tools/content/bin/Release/net11.0/shimcontent.dll" "$SBOX" "$SBOX/game/core" . | grep -v 'default colour instead' || true
echo "client: ready"
