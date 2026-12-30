// Compiles s&box's animation graphs (.ag) with s&box's own compiler: its editor's (game/editor/AnimGraph, MIT), which
// builds a graph through the engine's GraphBuilder, and so through the native interop: ours (engine2, anim2/builder.rs).
// Each beside its source as <name>_c, and <name>+<variation>.ag_c for a variation of it.
//
//   shimgraph <sbox-public> <root folder> <path or folder under it>...
//
// A program of its own, not a part of shimcontent: it runs with the engine's interop up, as a game does.
using System.IO;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Runtime.Loader;
using static ShimGraph.Host;

if ( args.Length < 3 ) { Console.Error.WriteLine( "shimgraph <sbox-public> <root folder> <path or folder under it>..." ); return 2; }
var game = Path.GetFullPath( Path.Combine( args[0], "game" ) );
var root = Path.GetFullPath( args[1] );
var files = args[2..].Select( a => Path.Combine( root, a ) ).SelectMany( a => Directory.Exists( a ) ? Directory.EnumerateFiles( a, "*.ag", SearchOption.AllDirectories ) : [a] ).Order().ToList();
Resolve( game );
return Compile( game, root, files );

namespace ShimGraph
{
	static class Host
	{
		public static void Resolve( string game )
		{
			var natives = Path.Combine( game, "bin", "linuxsteamrt64" );
			AssemblyLoadContext.Default.Resolving += ( context, name ) => Path.Combine( game, "bin", "managed", name.Name + ".dll" ) is var file && File.Exists( file ) ? context.LoadFromAssemblyPath( file ) : null;
			AssemblyLoadContext.Default.ResolvingUnmanagedDll += ( _, name ) => NativeLibrary.TryLoad( Path.Combine( natives, name.EndsWith( ".so" ) ? name : name + ".so" ), out var handle ) ? handle : 0;
		}

		// not inlined: the engine's types are found only once Resolve has run
		[MethodImpl( MethodImplOptions.NoInlining )]
		public static int Compile( string game, string root, List<string> files )
		{
			Start( game );
			var (made, refused) = (0, 0);
			foreach ( var file in files )
			{
				var path = Path.GetRelativePath( root, file ).Replace( '\\', '/' ).ToLowerInvariant();
				try
				{
					var graph = (Data)typeof( Session ).GetMethod( "DeserializeGraph", Any ).Invoke( null, [File.ReadAllText( file )] );
					foreach ( var variation in graph.Variations.All.Select( v => v.ID ).ToList() )
					{
						var result = Editor.AnimGraph.Compiler.Compile( graph, variation );
						foreach ( var w in result.Warnings ) Console.WriteLine( $"{path}: {w.Message}" );
						if ( result.Failed ) throw new InvalidDataException( "it doesn't compile" );
						var to = Path.Combine( root, variation == Variation.DefaultVariationID ? path : Variation.GetResourcePath( path, variation ) ) + "_c";
						Directory.CreateDirectory( Path.GetDirectoryName( to ) );
						File.WriteAllBytes( to, Container( result.Definition ) );
						made++;
					}
				}
				catch ( Exception e )
				{
					while ( e is TargetInvocationException { InnerException: { } inner } ) e = inner;
					Console.WriteLine( $"{path}: not compiled: {(e is NullReferenceException ? e : e.Message)}" );
					refused++;
				}
			}
			Console.WriteLine( $"{made} compiled, {refused} not" );
			Console.Out.Flush();
			return refused == 0 ? 0 : 1;
		}

		const BindingFlags Any = BindingFlags.Static | BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;

		/// <summary>The engine as far as its unit tests start it: interop, and the types the editor looks nodes up in.</summary>
		static void Start( string game )
		{
			var engine = typeof( Game ).Assembly;
			engine.GetType( "Sandbox.Application" ).GetProperty( "IsUnitTest", Any ).SetValue( null, true ); // no crash reports
			engine.GetType( "NetCore" ).GetMethod( "InitializeInterop", Any ).Invoke( null, [game] );
			var library = typeof( Sandbox.Internal.TypeLibrary );
			object Types( params Assembly[] of )
			{
				var types = Activator.CreateInstance( library, Any, null, [null], null );
				library.GetMethod( "AddIntrinsicTypes", Any ).Invoke( types, null );
				foreach ( var a in of ) library.GetMethod( "AddAssembly", Any, [typeof( Assembly ), typeof( bool )] ).Invoke( types, [a, a == typeof( Host ).Assembly] ); // ours, whole: the nodes
				return types;
			}
			var context = engine.GetType( "Sandbox.Engine.GlobalContext" );
			context.GetProperty( "TypeLibrary", Any ).SetValue( context.GetProperty( "Current", Any ).GetValue( null ), Types( typeof( Vector3 ).Assembly, engine ) );
			typeof( Sandbox.Internal.GlobalToolsNamespace ).GetProperty( "EditorTypeLibrary", Any ).SetValue( null, Types( typeof( Vector3 ).Assembly, engine, typeof( Host ).Assembly ) );
		}

		/// <summary>A compiled resource of one block, its data: what the engine's own ResourceWriter makes.</summary>
		static byte[] Container( byte[] data )
		{
			var writer = typeof( Game ).Assembly.GetType( "Sandbox.Resources.ResourceWriter" );
			var w = Activator.CreateInstance( writer, true );
			writer.GetProperty( "ResourceVersion", Any ).SetValue( w, (ushort)1 );
			foreach ( var m in writer.GetMethods( Any ).Where( m => m.Name == "SetDataBlock" ) )
				if ( m.GetParameters() is [{ ParameterType: var t }] && t == typeof( byte[] ) ) { m.Invoke( w, [data] ); break; }
			return (byte[])writer.GetMethod( "ToArray", Any, [] ).Invoke( w, null );
		}
	}
}
