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
		var text = File.ReadAllText( file );
		if ( Models.Compile( path, text, out var refused ) is not { } bytes ) return refused;
		File.WriteAllBytes( file + "_c", bytes );
		// and the materials it wears
		foreach ( System.Text.RegularExpressions.Match m in System.Text.RegularExpressions.Regex.Matches( text, "\"([^\"]+\\.vmat)\"" ) )
			also( Path.Combine( roots[0], m.Groups[1].Value ) );
		return null;
	}

	static readonly Dictionary<string, PassModule> modules = new();

	static string Material( string file, string path, string[] roots )
	{
		string Find( string relative ) => roots.Select( r => Path.Combine( r, relative ) ).FirstOrDefault( File.Exists );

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
			var to = Path.Combine( roots[0], generated.Path + "_c" );
			var name = compiled.Variables.First( v => v.Path == generated.Path ).Name;
			if ( textures.Make( inputs.Textures.First( t => t.Name == name ), inputs, material, out var refused ) is not { } bytes ) return $"{name}: {refused}";
			Directory.CreateDirectory( Path.GetDirectoryName( to ) );
			File.WriteAllBytes( to, bytes );
		}
		foreach ( var missing in textures.Missing ) Console.WriteLine( $"{path}: {missing} isn't there or doesn't decode: its default colour instead" );

		var resource = new Resource( 1 );
		resource.Add( "DATA", Kv3.Write( Kv3.Parse( compiled.Data ) ) );
		File.WriteAllBytes( file + "_c", resource.ToArray() );
		return null;
	}
}
