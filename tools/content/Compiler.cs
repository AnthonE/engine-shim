using Borealis.Shaders;
using Borealis.Slang;

namespace ShimContent;

static class Compiler
{
	public static int Run( string game, string root, string[] wanted )
	{
		var files = new List<string>();
		foreach ( var w in wanted )
		{
			var at = Path.Combine( root, w );
			if ( Directory.Exists( at ) ) files.AddRange( Directory.EnumerateFiles( at, "*", SearchOption.AllDirectories ).Where( f => Path.GetExtension( f ) is ".vmat" or ".vmdl" or ".skel" or ".anim" ) );
			else if ( File.Exists( at ) ) files.Add( at );
			else Console.WriteLine( $"{w}: not there" );
		}

		// the root's own files first, then the engine's
		string[] roots = [root, Path.Combine( game, "core" )];
		var (made, refused) = (0, 0);
		var seen = new System.Collections.Concurrent.ConcurrentDictionary<string, bool>( files.Select( f => KeyValuePair.Create( f, true ) ) );
		foreach ( var r in roots ) Files( r ); // listed before what's made here is among them
		// every file, then the materials those turned out to wear
		for ( var wave = seen.Keys.Order().ToList(); wave.Count > 0; )
		{
			var next = new System.Collections.Concurrent.ConcurrentQueue<string>();
			Parallel.ForEach( wave, new ParallelOptions { MaxDegreeOfParallelism = Environment.ProcessorCount }, file => One( file, f => { if ( seen.TryAdd( f, true ) ) next.Enqueue( f ); } ) );
			wave = next.Order().ToList();
		}
		Console.WriteLine( $"{made} compiled, {refused} not" );
		return refused == 0 ? 0 : 1;

		void One( string file, Action<string> also )
		{
			var path = Path.GetRelativePath( root, file ).Replace( '\\', '/' );
			string why;
			try
			{
				why = Path.GetExtension( file ) switch
				{
					".vmdl" => Model( file, path, also, roots ),
					".skel" or ".anim" => Animation( file, path, roots ),
					_ => Material( file, path, roots ),
				};
			}
			catch ( Exception e ) when ( e is FormatException or IOException or InvalidDataException or ArgumentException or KeyNotFoundException )
			{
				why = e.Message;
			}
			catch ( Exception e ) when ( e is DllNotFoundException or EntryPointNotFoundException )
			{
				why = "no libshimmesh.so beside this, or an old one (tools/client.sh builds it)";
			}
			if ( why is null ) { Interlocked.Increment( ref made ); return; }
			Interlocked.Increment( ref refused );
			Console.WriteLine( $"{path}: not compiled: {why}" );
		}
	}

	static string Model( string file, string path, Action<string> also, string[] roots )
	{
		var model = new Models( path.ToLowerInvariant(), f => Find( roots, f ), ( _, name ) => NamedMaterial( roots, path, name ) );
		File.WriteAllBytes( Compiled( roots[0], path ), model.Compile( File.ReadAllText( file ) ) );
		if ( model.LeftOut.Count > 0 ) Console.WriteLine( $"{path}: without {string.Join( ", ", model.LeftOut )}" );
		foreach ( var m in model.Materials ) if ( Find( roots[..1], m ) is { } at ) also( at );
		return null;
	}

	/// <summary>A skeleton or a clip of AnimGraph 2's.</summary>
	static string Animation( string file, string path, string[] roots )
	{
		if ( Kv3.Parse( File.ReadAllText( file ) ) is not Kv3.Table t ) return "not a table";
		var (data, leftOut) = Animations.Compile( t, f => Find( roots, f ) );
		var resource = new Resource( 0 );
		resource.Add( "DATA", Kv3.Write( data ) );
		File.WriteAllBytes( Compiled( roots[0], path ), resource.ToArray() );
		if ( leftOut.Count > 0 ) Console.WriteLine( $"{path}: without {string.Join( ", ", leftOut )}" );
		return null;
	}

	/// <summary>Where a source compiles to: its path in small letters, as the engine asks for it.</summary>
	static string Compiled( string root, string path )
	{
		var at = Path.Combine( root, path.ToLowerInvariant() + "_c" );
		Directory.CreateDirectory( Path.GetDirectoryName( at ) );
		return at;
	}

	static readonly Dictionary<string, Dictionary<string, string>> listed = new();

	static Dictionary<string, string> Files( string root )
	{
		if ( listed.TryGetValue( root, out var known ) ) return known;
		var files = new Dictionary<string, string>( StringComparer.OrdinalIgnoreCase );
		foreach ( var f in Directory.EnumerateFiles( root, "*", SearchOption.AllDirectories ) ) files.TryAdd( Path.GetRelativePath( root, f ).Replace( '\\', '/' ), f );
		return listed[root] = files;
	}

	/// <summary>A file by its path in the game, whatever its case (its makers were on Windows); or null.</summary>
	static string Find( string[] roots, string path ) => roots.Select( r => Files( r ).GetValueOrDefault( path.Replace( '\\', '/' ) ) ).FirstOrDefault( f => f is not null );

	/// <summary>The material of this name nearest a model: the one whose path starts most as its does.</summary>
	static string NamedMaterial( string[] roots, string model, string name )
	{
		static int Shared( string a, string b ) => a.Zip( b ).TakeWhile( c => char.ToLowerInvariant( c.First ) == char.ToLowerInvariant( c.Second ) ).Count();
		return Files( roots[0] ).Keys.Where( f => Path.GetFileName( f ).Equals( name + ".vmat", StringComparison.OrdinalIgnoreCase ) ).OrderByDescending( f => Shared( f, model ) ).FirstOrDefault()?.ToLowerInvariant();
	}

	static readonly Dictionary<string, PassModule> modules = new();
	// textures made this run: a name has its definition's hash in it, so the same name is the same texture
	static readonly System.Collections.Concurrent.ConcurrentDictionary<string, bool> generatedNow = new();

	static string Material( string file, string path, string[] roots )
	{
		string Find( string relative ) => Compiler.Find( roots, relative );

		var material = VmatSource.Parse( File.ReadAllText( file ) );
		if ( MaterialCompile.ShaderName( material.Shader ) is not { } named ) return $"it names no shader (\"{material.Shader}\")";
		var shader = ShaderAliases.Resolve( named );
		if ( Find( shader ) is not { } source ) return $"no shader {shader}";
		PassModule module;
		lock ( modules ) if ( !modules.TryGetValue( source, out module ) )
			modules[source] = module = PassModule.FromText( source, File.ReadAllText( source ), roots.SelectMany( r => new[] { Path.Combine( r, "shaders" ), r } ).ToList() );
		var inputs = MaterialInputs.Read( module, material.Features );
		var compiled = MaterialCompile.Compile( material, path, shader, inputs, f => Find( f ) is not null );

		// its textures, under the names it gives them
		var textures = new Textures( f => Find( f ) is { } at ? File.ReadAllBytes( at ) : null );
		foreach ( var generated in compiled.Generated )
		{
			var to = Compiled( roots[0], generated.Path );
			if ( generatedNow.ContainsKey( to ) ) continue;
			var name = compiled.Variables.First( v => v.Path == generated.Path ).Name;
			if ( textures.Make( inputs.Textures.First( t => t.Name == name ), inputs, material, out var refused ) is not { } bytes ) return $"{name}: {refused}";
			if ( !generatedNow.TryAdd( to, true ) ) continue; // another material's, made meanwhile
			File.WriteAllBytes( to, bytes );
		}
		foreach ( var missing in textures.Missing ) Console.WriteLine( $"{path}: {missing} isn't there or doesn't decode: its default colour instead" );

		var resource = new Resource( 1 );
		resource.Add( "DATA", Kv3.Write( Kv3.Parse( compiled.Data ) ) );
		File.WriteAllBytes( Compiled( roots[0], path ), resource.ToArray() );
		return null;
	}
}
