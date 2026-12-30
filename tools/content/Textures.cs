using System.Buffers.Binary;

using Borealis.Slang;

namespace ShimContent;

using Vector2 = System.Numerics.Vector2;
using Vector3 = System.Numerics.Vector3;
using Vector4 = System.Numerics.Vector4;

/// <summary>
/// The textures a material's shader makes from its input images (Texture2D g_tColor &lt; Channel( RGB, Box( TextureColor ), Srgb ) ... &gt;),
/// made as those lines say: each output channel from its inputs, mipped. s&amp;box compiles these natively. Colours are
/// written as BC7 whichever compressed format the shader asks for, and one and two channels as BC4 and BC5; packed normals
/// and what has transparency stay as they are (the BC7 encoder there is keeps neither well), as does what's small. Each mip
/// is zstd's where that saves enough, as sbox-public's VTexWriter has it.
/// </summary>
sealed class Textures( Func<string, byte[]> readFile )
{
	readonly record struct Image( int Width, int Height, Vector4[] Pixels )
	{
		/// <summary>The texel at a place, 0 to 1 across: how inputs of different sizes meet.</summary>
		public Vector4 At( float u, float v )
		{
			var (x, y) = (Math.Clamp( (int)(u * Width), 0, Width - 1 ), Math.Clamp( (int)(v * Height), 0, Height - 1 ));
			return Pixels[y * Width + x];
		}
	}

	readonly Dictionary<string, Image?> images = new( StringComparer.OrdinalIgnoreCase );

	/// <summary>The texture compiled, or null and why not.</summary>
	public byte[] Make( MaterialInputs.Texture texture, MaterialInputs inputs, VmatSource material, out string refused )
	{
		refused = texture.Type is "2D" ? null : $"a {texture.Type} texture";
		if ( refused is not null ) return null;

		var sources = new Dictionary<string, Image>();
		foreach ( var name in texture.Channels.SelectMany( c => c.Inputs ).Distinct() ) sources[name] = Source( inputs.Inputs[name], material.Value( name ) );
		var (width, height) = (sources.Values.Max( s => s.Width ), sources.Values.Max( s => s.Height ));

		// smallest mip first in the file, each made from the inputs' own mips: a normal averages as a normal, not as its packing
		var levels = new List<byte[]>();
		for ( var level = 0; ; level++ )
		{
			var (w, h) = (Math.Max( width >> level, 1 ), Math.Max( height >> level, 1 ));
			levels.Add( Pack( texture, sources, w, h, out refused ) );
			if ( refused is not null ) return null;
			if ( w == 1 && h == 1 ) break;
			foreach ( var (name, image) in sources.ToArray() )
				if ( image.Width > Math.Max( w / 2, 1 ) || image.Height > Math.Max( h / 2, 1 ) ) sources[name] = Halve( image, inputs.Inputs[name] );
		}

		var header = new byte[40];
		BinaryPrimitives.WriteUInt16LittleEndian( header, 1 );
		for ( var c = 0; c < 4; c++ ) BinaryPrimitives.WriteSingleLittleEndian( header.AsSpan( 4 + 4 * c ), 1 );
		BinaryPrimitives.WriteUInt16LittleEndian( header.AsSpan( 20 ), (ushort)width );
		BinaryPrimitives.WriteUInt16LittleEndian( header.AsSpan( 22 ), (ushort)height );
		BinaryPrimitives.WriteUInt16LittleEndian( header.AsSpan( 24 ), 1 );
		var exact = texture.Channels.Any( c => c.Algorithm.StartsWith( "HemiOct" ) ) || levels[0].Where( ( _, i ) => i % 4 == 3 ).Any( a => a != 255 );
		// blocks of 4x4: not worth it for a small one, and not for one that isn't whole blocks
		var format = width < 16 || height < 16 || width % 4 != 0 || height % 4 != 0 ? Rgba : texture.Format switch { "DXT1" or "DXT3" or "DXT5" or "BC7" when !exact => Bc7, "ATI1N" => Bc4, "ATI2N" => Bc5, _ => Rgba };
		header[26] = format;
		for ( var l = 0; l < levels.Count; l++ ) levels[l] = Blocks( levels[l], Math.Max( width >> l, 1 ), Math.Max( height >> l, 1 ), format );
		header[27] = (byte)levels.Count;
		levels.Reverse();
		var data = new MemoryStream();
		data.Write( header );
		if ( Squeeze( levels ) )
		{
			// where the extra data is and how many; one: each mip's size as stored, largest first
			// (VTEX_EXTRA_DATA_COMPRESSED_MIP_SIZE). Places are from where each is written
			data.SetLength( 32 );
			data.Position = 32;
			foreach ( var i in new[] { 8, 1, 4, 8, 12, 2, 8, levels.Count } ) data.Write( BitConverter.GetBytes( i ) );
			foreach ( var l in Enumerable.Reverse( levels ) ) data.Write( BitConverter.GetBytes( l.Length ) );
		}
		var file = new Resource( 1 );
		file.Add( "DATA", data.ToArray() );
		return file.ToArray( levels.SelectMany( x => x ).ToArray() );
	}

	/// <summary>Each level compressed where that saves a twentieth and 32 KiB of it; whether any was.</summary>
	static bool Squeeze( List<byte[]> levels )
	{
		var any = false;
		using var zstd = new ZstdSharp.Compressor( 9 );
		for ( var l = 0; l < levels.Count; l++ )
		{
			if ( levels[l].Length <= 32 * 1024 ) continue;
			var less = zstd.Wrap( levels[l] ).ToArray();
			if ( less.Length * 100L >= levels[l].Length * 95L || less.Length >= levels[l].Length - 32 * 1024 ) continue;
			levels[l] = less;
			any = true;
		}
		return any;
	}

	const byte Rgba = 4, Bc7 = 20, Bc5 = 21, Bc4 = 27; // VTEX_FORMAT_

	delegate byte[] EncodeChain( ReadOnlySpan<byte> rgba, int width, int height, int mips );
	// sbox-public's own encoder, which it keeps to itself
	static readonly EncodeChain bc7 = System.Reflection.Assembly.Load( "Borealis.Source2" ).GetType( "Borealis.Source2.Compression.Bc7Encoder", true )
		.GetMethod( "EncodeChain", System.Reflection.BindingFlags.Static | System.Reflection.BindingFlags.NonPublic ).CreateDelegate<EncodeChain>();

	static byte[] Blocks( byte[] rgba, int width, int height, byte format )
	{
		if ( format == Rgba ) return rgba;
		if ( format == Bc7 ) return bc7( rgba, width, height, 1 );
		var channels = format == Bc5 ? 2 : 1;
		var (across, down) = ((width + 3) / 4, (height + 3) / 4);
		var made = new byte[across * down * 8 * channels];
		Span<byte> texels = stackalloc byte[16];
		for ( var b = 0; b < across * down; b++ )
		{
			for ( var c = 0; c < channels; c++ )
			{
				for ( var i = 0; i < 16; i++ )
				{
					var (x, y) = (Math.Min( b % across * 4 + i % 4, width - 1 ), Math.Min( b / across * 4 + i / 4, height - 1 ));
					texels[i] = rgba[(y * width + x) * 4 + c];
				}
				OneChannel( texels, made.AsSpan( (b * channels + c) * 8, 8 ) );
			}
		}
		return made;
	}

	/// <summary>A BC4 block: its most and least, and for each texel which of the eight steps between them is nearest.</summary>
	static void OneChannel( ReadOnlySpan<byte> texels, Span<byte> block )
	{
		var (most, least) = ((int)texels[0], (int)texels[0]);
		foreach ( var t in texels ) (most, least) = (Math.Max( most, t ), Math.Min( least, t ));
		(block[0], block[1]) = ((byte)most, (byte)least);
		if ( most == least ) return;
		var bits = 0UL;
		for ( var i = 0; i < 16; i++ )
		{
			var step = (int)MathF.Round( (most - texels[i]) * 7f / (most - least) ); // 0 the most, 7 the least
			bits |= (ulong)(step == 0 ? 0 : step == 7 ? 1 : step + 1) << 3 * i;
		}
		for ( var i = 0; i < 6; i++ ) block[2 + i] = (byte)(bits >> 8 * i);
	}

	byte[] Pack( MaterialInputs.Texture texture, Dictionary<string, Image> sources, int width, int height, out string refused )
	{
		var made = new byte[width * height * 4];
		for ( var i = 3; i < made.Length; i += 4 ) made[i] = 255;
		refused = null;
		foreach ( var channel in texture.Channels )
		{
			var from = channel.Inputs.Select( n => sources[n] ).ToArray();
			Func<float, float, Vector4> value = channel.Algorithm switch
			{
				// a mip's coverage isn't kept to the first's: an alpha-tested edge thins in the distance
				"Box" or "Box3" or "PreserveCoverage" or "AlphaWeighted" => ( u, v ) => Encode( from[0].At( u, v ), channel.Srgb ),
				"HemiOctIsoRoughness_RG_B" => ( u, v ) =>
				{
					var rough = from.Length > 1 ? from[1].At( u, v ).X : 1;
					var (x, y) = HemiOct( from[0].At( u, v ) );
					return new Vector4( x, y, rough, 1 );
				},
				"HemiOctNormal" => ( u, v ) => { var (x, y) = HemiOct( from[0].At( u, v ) ); return new Vector4( x, y, 0, 1 ); },
				_ => null,
			};
			if ( value is null ) { refused = $"channels made by {channel.Algorithm}"; return null; }
			var to = channel.Channels.Select( c => "RGBA".IndexOf( char.ToUpperInvariant( c ) ) ).ToArray();
			// one channel out takes the first in; several take theirs in order
			for ( var y = 0; y < height; y++ )
			{
				for ( var x = 0; x < width; x++ )
				{
					var texel = value( (x + 0.5f) / width, (y + 0.5f) / height );
					for ( var k = 0; k < to.Length; k++ ) made[(y * width + x) * 4 + to[k]] = (byte)(Math.Clamp( texel[k], 0, 1 ) * 255 + 0.5f);
				}
			}
		}
		return made;
	}

	/// <summary>A tangent-space normal (0 to 1 a component) as DecodeHemiOctahedronNormal (shaders/sbox/shading.slangh) reads it back.</summary>
	static (float, float) HemiOct( Vector4 texel )
	{
		var n = new Vector3( texel.X, texel.Y, texel.Z ) * 2 - Vector3.One;
		n.Z = MathF.Max( n.Z, 0 );
		n /= MathF.Max( MathF.Abs( n.X ) + MathF.Abs( n.Y ) + n.Z, 1e-6f );
		return ((n.X + n.Y + 1.00392163f) / 2, (n.X - n.Y + 1.00392163f) / 2);
	}

	static float ToLinear( float c ) => c <= 0.04045f ? c / 12.92f : MathF.Pow( (c + 0.055f) / 1.055f, 2.4f );
	static float ToSrgb( float c ) => c <= 0.0031308f ? c * 12.92f : 1.055f * MathF.Pow( c, 1 / 2.4f ) - 0.055f;
	static Vector4 Encode( Vector4 v, bool srgb ) => srgb ? new( ToSrgb( v.X ), ToSrgb( v.Y ), ToSrgb( v.Z ), v.W ) : v;

	/// <summary>An input: the image the material names, the colour it gives, else the shader's own default. Colours in linear light.</summary>
	Image Source( MaterialInputs.Input input, string value )
	{
		Vector4 Read( Vector4 v ) => input.Srgb ? new( ToLinear( v.X ), ToLinear( v.Y ), ToLinear( v.Z ), v.W ) : v;
		if ( value is ['[', ..] )
		{
			var n = value.Trim( '[', ']', ' ' ).Split( ' ', StringSplitOptions.RemoveEmptyEntries ).Select( x => float.Parse( x, System.Globalization.CultureInfo.InvariantCulture ) ).ToArray();
			return new( 1, 1, [Read( Colour( n ) )] );
		}
		if ( !string.IsNullOrWhiteSpace( value ) && Load( value.Replace( '\\', '/' ) ) is { } file )
			return file with { Pixels = file.Pixels.Select( Read ).ToArray() };
		// one of the engine's defaults, which its repository hasn't: what it is in textures s&box compiled of it
		if ( value is not null && Path.GetFileNameWithoutExtension( value.Replace( '\\', '/' ) ).ToLowerInvariant() is var name && defaults.TryGetValue( name, out var known ) ) return new( 1, 1, [Read( Colour( [known] ) )] );
		return new( 1, 1, [Read( Colour( input.Default ?? [1] ) )] );
	}

	static readonly Dictionary<string, float> defaults = new() { ["default"] = 0.5f, ["default_color"] = 0.73f, ["default_rough"] = 0.5f, ["default_metal"] = 0, ["default_ao"] = 1, ["default_mask"] = 1, ["default_detailmask"] = 1, ["default_selfillum"] = 0 };

	static Vector4 Colour( float[] v ) => v.Length switch
	{
		0 => Vector4.One,
		1 => new( v[0], v[0], v[0], 1 ),
		2 => new( v[0], v[1], 0, 1 ),
		_ => new( v[0], v[1], v[2], 1 ),
	};

	Image? Load( string path )
	{
		if ( images.TryGetValue( path, out var known ) ) return known;
		Image? loaded = null;
		if ( readFile( path ) is { } bytes )
		{
			using var bitmap = Sandbox.Bitmap.CreateFromBytes( bytes );
			if ( bitmap is not null ) loaded = new( bitmap.Width, bitmap.Height, bitmap.GetPixels().Select( c => new Vector4( c.r, c.g, c.b, c.a ) ).ToArray() );
		}
		if ( loaded is null ) Missing.Add( path );
		return images[path] = loaded;
	}

	/// <summary>Images named that aren't there or don't decode: their shader's default colour went in their place.</summary>
	public readonly HashSet<string> Missing = new( StringComparer.OrdinalIgnoreCase );

	static Image Halve( Image from, MaterialInputs.Input input )
	{
		var (w, h) = (Math.Max( from.Width / 2, 1 ), Math.Max( from.Height / 2, 1 ));
		var normal = input.Processor == "NormalizeNormals";
		var to = new Vector4[w * h];
		for ( var y = 0; y < h; y++ )
		{
			for ( var x = 0; x < w; x++ )
			{
				Vector4 At( int i, int j ) => from.Pixels[Math.Min( y * 2 + j, from.Height - 1 ) * from.Width + Math.Min( x * 2 + i, from.Width - 1 )];
				var sum = (At( 0, 0 ) + At( 1, 0 ) + At( 0, 1 ) + At( 1, 1 )) / 4;
				if ( normal )
				{
					var n = new Vector3( sum.X, sum.Y, sum.Z ) * 2 - Vector3.One;
					if ( n.LengthSquared() > 1e-9f ) sum = new( (Vector3.Normalize( n ) + Vector3.One) / 2, sum.W );
				}
				to[y * w + x] = sum;
			}
		}
		return new( w, h, to );
	}
}
