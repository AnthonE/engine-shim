// Compiles what s&box's compiled content is made from, as far as its open code and this go: materials (sbox-public's own
// MaterialCompile), the textures their shaders make of their images, models, and AnimGraph 2's skeletons and clips. Each
// beside its source as <name>_c, for Borealis and engine2 to read.
//
//   shimcontent <sbox-public> <root folder> <path or folder under it>...
//
// Not here: animation graphs (tools/graphs), cubemaps (a sky's), and an image s&box's own Bitmap doesn't read.
using System.Reflection;
using System.Runtime.Loader;

if ( args.Length < 3 ) { Console.Error.WriteLine( "shimcontent <sbox-public> <root folder> <path or folder under it>..." ); return 2; }
var game = Path.GetFullPath( Path.Combine( args[0], "game" ) );
AssemblyLoadContext.Default.Resolving += ( context, name ) =>
{
	var file = Path.Combine( game, "bin", "managed", name.Name + ".dll" );
	return File.Exists( file ) ? context.LoadFromAssemblyPath( file ) : null;
};
AssemblyLoadContext.Default.ResolvingUnmanagedDll += ( _, name ) =>
	System.Runtime.InteropServices.NativeLibrary.TryLoad( Path.Combine( game, "bin", "linuxsteamrt64", name.EndsWith( ".so" ) ? name : name + ".so" ), out var handle ) ? handle : 0;
return ShimContent.Compiler.Run( game, Path.GetFullPath( args[1] ), args[2..] );
