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
			if ( Directory.Exists( at ) ) files.AddRange( Directory.EnumerateFiles( at, "*", SearchOption.AllDirectories ).Where( f => f.EndsWith( ".vmat" ) || f.EndsWith( ".vmdl" ) ) );
			else if ( File.Exists( at ) ) files.Add( at );
			else Console.WriteLine( $"{w}: not there" );
		}

		// the root's own files first, then the engine's
		string[] roots = [root, Path.Combine( game, "core" )];
		var (made, refused) = (0, 0);
		var queue = new Queue<string>( files );
		var seen = new HashSet<string>( files );
		while ( queue.TryDequeue( out var file ) )
		{
			var path = Path.GetRelativePath( root, file ).Replace( '\\', '/' );
			string why;
			try
			{
				why = file.EndsWith( ".vmdl" ) ? Model( file, path, f => { if ( File.Exists( f ) && seen.Add( f ) ) queue.Enqueue( f ); }, roots ) : Material( file, path, roots );
			}
			catch ( Exception e ) when ( e is FormatException or IOException or InvalidDataException or ArgumentException or KeyNotFoundException )
			{
				why = e.Message;
			}
			if ( why is null ) made++;
			else { refused++; Console.WriteLine( $"{path}: not compiled: {why}" ); }
		}
		Console.WriteLine( $"{made} compiled, {refused} not" );
		return refused == 0 ? 0 : 1;
	}

	static string Model( string file, string path, Action<string> also, string[] roots )
	{
		var model = new Models( path.ToLowerInvariant(), f => Find( roots, f ), ( _, name ) => NamedMaterial( roots, path, name ) );
		try
		{
			File.WriteAllBytes( Compiled( roots[0], path ), model.Compile( File.ReadAllText( file ) ) );
		}
		catch ( DllNotFoundException )
		{
			return "no libshimmesh.so beside this (tools/client.sh builds it)";
		}
		if ( model.LeftOut.Count > 0 ) Console.WriteLine( $"{path}: without {string.Join( ", ", model.LeftOut )}" );
		foreach ( var m in model.Materials ) if ( Find( roots[..1], m ) is { } at ) also( at );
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

	static string Material( string file, string path, string[] roots )
	{
		string Find( string relative ) => Compiler.Find( roots, relative );

		var material = VmatSource.Parse( File.ReadAllText( file ) );
		if ( MaterialCompile.ShaderName( material.Shader ) is not { } named ) return $"it names no shader (\"{material.Shader}\")";
		var shader = ShaderAliases.Resolve( named );
		if ( Find( shader ) is not { } source ) return $"no shader {shader}";
		if ( !modules.TryGetValue( source, out var module ) )
			modules[source] = module = PassModule.FromText( source, File.ReadAllText( source ), roots.SelectMany( r => new[] { Path.Combine( r, "shaders" ), r } ).ToList() );
		var inputs = MaterialInputs.Read( module, material.Features );
		var compiled = MaterialCompile.Compile( material, path, shader, inputs, f => Find( f ) is not null );

		// its textures, under the names it gives them
		var textures = new Textures( f => Find( f ) is { } at ? File.ReadAllBytes( at ) : null );
		foreach ( var generated in compiled.Generated )
		{
			var to = Compiled( roots[0], generated.Path );
			var name = compiled.Variables.First( v => v.Path == generated.Path ).Name;
			if ( textures.Make( inputs.Textures.First( t => t.Name == name ), inputs, material, out var refused ) is not { } bytes ) return $"{name}: {refused}";
			File.WriteAllBytes( to, bytes );
		}
		foreach ( var missing in textures.Missing ) Console.WriteLine( $"{path}: {missing} isn't there or doesn't decode: its default colour instead" );

		var resource = new Resource( 1 );
		resource.Add( "DATA", Kv3.Write( Kv3.Parse( compiled.Data ) ) );
		File.WriteAllBytes( Compiled( roots[0], path ), resource.ToArray() );
		return null;
	}
}
