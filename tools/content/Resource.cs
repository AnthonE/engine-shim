using System.Buffers.Binary;
using System.Text;

namespace ShimContent;

/// <summary>
/// Source 2's compiled resource container, as sbox-public's ResourceWriter writes it: a header, a list of blocks by
/// four-letter tag, the blocks, and what streams (a texture's mips) after them.
/// </summary>
sealed class Resource( ushort version )
{
	readonly List<(string Tag, byte[] Data)> blocks = new();

	/// <summary>A block, by its number: what a model's CTRL block names its meshes' blocks by.</summary>
	public int Add( string tag, byte[] data )
	{
		blocks.Add( (tag, data) );
		return blocks.Count - 1;
	}

	public byte[] ToArray( byte[] streaming = null )
	{
		var at = 16 + 12 * blocks.Count;
		var starts = new List<int>();
		foreach ( var (_, data) in blocks )
		{
			at = (at + 15) & ~15;
			starts.Add( at );
			at += data.Length;
		}
		var file = new byte[at + (streaming?.Length ?? 0)];
		BinaryPrimitives.WriteInt32LittleEndian( file, at );
		BinaryPrimitives.WriteUInt16LittleEndian( file.AsSpan( 4 ), 12 );
		BinaryPrimitives.WriteUInt16LittleEndian( file.AsSpan( 6 ), version );
		BinaryPrimitives.WriteInt32LittleEndian( file.AsSpan( 8 ), 8 );
		BinaryPrimitives.WriteInt32LittleEndian( file.AsSpan( 12 ), blocks.Count );
		for ( var i = 0; i < blocks.Count; i++ )
		{
			var entry = 16 + 12 * i;
			Encoding.ASCII.GetBytes( blocks[i].Tag, file.AsSpan( entry, 4 ) );
			BinaryPrimitives.WriteInt32LittleEndian( file.AsSpan( entry + 4 ), starts[i] - (entry + 4) );
			BinaryPrimitives.WriteInt32LittleEndian( file.AsSpan( entry + 8 ), blocks[i].Data.Length );
			blocks[i].Data.CopyTo( file, starts[i] );
		}
		streaming?.CopyTo( file, at );
		return file;
	}
}

/// <summary>
/// KeyValues 3: read from text (what sbox-public's MaterialCompile gives, a .vmdl), and written as binary, version 2,
/// uncompressed. A table is a list of pairs, an array an object[]; bools, longs, doubles and strings are themselves.
/// </summary>
static class Kv3
{
	public sealed class Table : List<(string Key, object Value)>
	{
		public void Add( string key, object value ) => Add( (key, value) );
		public object this[string key] => this.LastOrDefault( x => x.Key == key ).Value;
	}

	// ---- text

	public static object Parse( string text )
	{
		var at = 0;
		var value = Value( text, ref at );
		Space( text, ref at );
		if ( at < text.Length ) throw new FormatException( $"KV3: text after the value at {at}" );
		return value;
	}

	static void Space( string s, ref int at )
	{
		while ( at < s.Length )
		{
			if ( char.IsWhiteSpace( s[at] ) ) { at++; continue; }
			var close = Starts( s, at, "<!--" ) ? "-->" : Starts( s, at, "/*" ) ? "*/" : Starts( s, at, "//" ) ? "\n" : null;
			if ( close is null ) return;
			var end = s.IndexOf( close, at + 2, StringComparison.Ordinal );
			at = end < 0 ? s.Length : end + close.Length;
		}
	}

	static bool Starts( string s, int at, string with ) => string.CompareOrdinal( s, at, with, 0, with.Length ) == 0;

	static string Word( string s, ref int at )
	{
		var start = at;
		while ( at < s.Length && (char.IsLetterOrDigit( s[at] ) || s[at] is '_' or '.' or '-' or '+') ) at++;
		return s[start..at];
	}

	static string Quoted( string s, ref int at )
	{
		if ( Starts( s, at, "\"\"\"" ) )
		{
			var end = s.IndexOf( "\"\"\"", at + 3, StringComparison.Ordinal );
			if ( end < 0 ) throw new FormatException( $"KV3: an unclosed string at {at}" );
			var body = s[(at + 3)..end];
			at = end + 3;
			return body.TrimStart( '\r' ).TrimStart( '\n' ).TrimEnd( '\n' ).TrimEnd( '\r' );
		}
		var text = new StringBuilder();
		for ( at++; at < s.Length && s[at] != '"'; at++ )
		{
			if ( s[at] != '\\' || at + 1 >= s.Length ) { text.Append( s[at] ); continue; }
			at++;
			text.Append( s[at] switch { 'n' => '\n', 't' => '\t', 'r' => '\r', var c => c } );
		}
		at++;
		return text.ToString();
	}

	static object Value( string s, ref int at )
	{
		Space( s, ref at );
		if ( at >= s.Length ) throw new FormatException( "KV3: nothing where a value should be" );
		if ( s[at] == '"' ) return Quoted( s, ref at );
		if ( s[at] == '{' )
		{
			var table = new Table();
			at++;
			while ( true )
			{
				Space( s, ref at );
				if ( at < s.Length && s[at] == ',' ) { at++; continue; }
				if ( at >= s.Length ) throw new FormatException( "KV3: an unclosed table" );
				if ( s[at] == '}' ) { at++; return table; }
				var key = s[at] == '"' ? Quoted( s, ref at ) : Word( s, ref at );
				Space( s, ref at );
				if ( key.Length == 0 || at >= s.Length || s[at] != '=' ) throw new FormatException( $"KV3: no '=' after \"{key}\" at {at}" );
				at++;
				table.Add( key, Value( s, ref at ) );
			}
		}
		if ( s[at] == '[' )
		{
			var items = new List<object>();
			at++;
			while ( true )
			{
				Space( s, ref at );
				if ( at < s.Length && s[at] == ',' ) { at++; continue; }
				if ( at >= s.Length ) throw new FormatException( "KV3: an unclosed array" );
				if ( s[at] == ']' ) { at++; return items.ToArray(); }
				items.Add( Value( s, ref at ) );
			}
		}
		var word = Word( s, ref at );
		// a flagged value (resource:"materials/x.vmat"): the value itself
		if ( word.Length > 0 && at < s.Length && s[at] == ':' ) { at++; return Value( s, ref at ); }
		if ( word is "true" ) return true;
		if ( word is "false" ) return false;
		if ( word is "null" ) return null;
		var invariant = System.Globalization.CultureInfo.InvariantCulture;
		if ( long.TryParse( word, invariant, out var whole ) ) return whole;
		if ( double.TryParse( word, invariant, out var number ) ) return number;
		throw new FormatException( $"KV3: \"{word}\" isn't a value, at {at}" );
	}

	// ---- binary: values in lanes by size, a table of strings, a list of types

	const uint Trailer = 0xFFEEDD00;

	public static byte[] Write( object root )
	{
		var ints = new List<int> { 0 };
		var longs = new List<byte[]>();
		var types = new List<byte>();
		var strings = new List<string>();
		var index = new Dictionary<string, int>( StringComparer.Ordinal );

		int String( string s )
		{
			if ( s.Length == 0 ) return -1;
			if ( index.TryGetValue( s, out var i ) ) return i;
			strings.Add( s );
			return index[s] = strings.Count - 1;
		}
		void Put( object v )
		{
			switch ( v )
			{
				case null: types.Add( 1 ); break;
				case bool b: types.Add( b ? (byte)13 : (byte)14 ); break;
				case int i: types.Add( 11 ); ints.Add( i ); break;
				case long l when l is >= int.MinValue and <= int.MaxValue: types.Add( 11 ); ints.Add( (int)l ); break;
				case long l: types.Add( 3 ); longs.Add( BitConverter.GetBytes( l ) ); break;
				case ulong u: types.Add( 4 ); longs.Add( BitConverter.GetBytes( u ) ); break;
				case float f: types.Add( 5 ); longs.Add( BitConverter.GetBytes( (double)f ) ); break;
				case double d: types.Add( 5 ); longs.Add( BitConverter.GetBytes( d ) ); break;
				case string s: types.Add( 6 ); ints.Add( String( s ) ); break;
				case Table t:
					types.Add( 9 );
					ints.Add( t.Count );
					foreach ( var (key, value) in t ) { ints.Add( String( key ) ); Put( value ); }
					break;
				case System.Collections.IEnumerable list:
					var items = list.Cast<object>().ToArray();
					types.Add( 8 );
					ints.Add( items.Length );
					foreach ( var item in items ) Put( item );
					break;
				default: throw new ArgumentException( $"KV3: a {v.GetType()}" );
			}
		}
		Put( root );
		ints[0] = strings.Count;

		var body = new MemoryStream();
		foreach ( var i in ints ) body.Write( BitConverter.GetBytes( i ) );
		while ( body.Length % 8 != 0 ) body.WriteByte( 0 );
		foreach ( var l in longs ) body.Write( l );
		var tables = body.Length;
		foreach ( var s in strings ) { body.Write( Encoding.UTF8.GetBytes( s ) ); body.WriteByte( 0 ); }
		body.Write( types.ToArray() );
		var stringsAndTypes = (int)(body.Length - tables);
		body.Write( BitConverter.GetBytes( Trailer ) );

		var file = new MemoryStream();
		var w = new BinaryWriter( file );
		w.Write( 0x4B563302u );
		w.Write( new Guid( "7412167c-06e9-4698-aff2-e63eb59037e7" ).ToByteArray() ); // format: generic
		w.Write( 0 ); // not compressed
		w.Write( (ushort)0 );
		w.Write( (ushort)0 );
		w.Write( 0 ); // no single bytes
		w.Write( ints.Count );
		w.Write( longs.Count );
		w.Write( stringsAndTypes );
		w.Write( (ushort)0 );
		w.Write( (ushort)0 );
		w.Write( (int)body.Length );
		w.Write( (int)body.Length );
		w.Write( 0 ); // no blobs
		w.Write( 0 );
		body.WriteTo( file );
		return file.ToArray();
	}
}
