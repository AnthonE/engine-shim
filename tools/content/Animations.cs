// AnimGraph 2's skeletons (.skel) and clips (.anim), from the FBX files they name: what engine2 (anim2/res.rs) and s&box's
// native read, as s&box's tests write it (Tests/Sandbox.Test.Integration/Resources/CompiledAnimationBoundsTests.cs, MIT).
// A clip keeps only what moves: a track that doesn't is a constant, one that does 16 bits a number, 48 a turn.
using System.Collections.Concurrent;

namespace ShimContent;

using Vector3 = System.Numerics.Vector3;
using Quaternion = System.Numerics.Quaternion;
using Matrix = System.Numerics.Matrix4x4;

static class Animations
{
	/// <summary>A bone in its parent's space.</summary>
	readonly record struct Place( Vector3 At, Quaternion Turn, float Scale );

	sealed record Rig( string[] Bones, int[] Parents, Place[] Reference );

	// a file is many clips'
	static readonly ConcurrentDictionary<(string, int), Lazy<MeshFile.Take>> takes = new();
	static MeshFile.Take Take( string at, int take ) => takes.GetOrAdd( (at, take), k => new( () => MeshFile.ReadTake( k.Item1, k.Item2 ) ) ).Value;

	public static (Kv3.Table Data, List<string> LeftOut) Compile( Kv3.Table t, Func<string, string> find )
	{
		var leftOut = new List<string>();
		return (t["_class"] as string) switch
		{
			"CSkeletonDocument" => (Skeleton( t, find, leftOut ), leftOut),
			"CClipDocument" => (Clip( t, find, leftOut ), leftOut),
			var c => throw new InvalidDataException( $"a {c}" ),
		};
	}

	static float Number( Kv3.Table t, string key, float otherwise ) => t[key] is { } v and (long or double) ? Convert.ToSingle( v ) : otherwise;
	static string Named( object v ) => v as string ?? (v as Kv3.Table)?["Path"] as string ?? "";
	static string Source( Func<string, string> find, string name ) => find( name ) ?? throw new FileNotFoundException( $"no {name}" );

	static Rig ReadRig( Kv3.Table t, Func<string, string> find )
	{
		var file = Source( find, t["m_sourceFilename"] as string ?? "" );
		var take = Take( file, -1 );
		if ( take.Bones.Length == 0 ) throw new InvalidDataException( $"{Path.GetFileName( file )} has no bones" );
		// from the bone it says, if it says one: that and what's on it
		var root = t["m_rootBoneName"] as string ?? "";
		var from = root.Length > 0 ? Array.FindIndex( take.Bones, b => Models.Plain( b.Name ).Equals( Models.Plain( root ), StringComparison.OrdinalIgnoreCase ) ) : -1;
		if ( root.Length > 0 && from < 0 ) throw new InvalidDataException( $"no bone {root}" );
		var kept = new List<int>();
		for ( var i = 0; i < take.Bones.Length; i++ ) if ( from < 0 || i == from || kept.Contains( take.Bones[i].Parent ) ) kept.Add( i );
		var names = kept.Select( i => Models.Plain( take.Bones[i].Name ) ).ToArray();
		var parents = kept.Select( i => kept.IndexOf( take.Bones[i].Parent ) ).ToArray();
		return new( names, parents, Locals( take, 0, names, parents, null, Number( t, "m_flGlobalScale", 1 ) ) );
	}

	/// <summary>A frame of a take as a rig's bones have it, by their names; one the file hasn't stays in the rig's pose.</summary>
	static Place[] Locals( MeshFile.Take take, int frame, string[] names, int[] parents, Place[] rest, float scale )
	{
		var import = Models.Axes( take.File ) * Matrix.CreateScale( scale );
		var world = new Matrix[names.Length];
		var places = new Place[names.Length];
		for ( var i = 0; i < names.Length; i++ )
		{
			var above = parents[i] >= 0 ? world[parents[i]] : Matrix.Identity;
			var k = Array.FindIndex( take.Bones, b => Models.Plain( b.Name ).Equals( names[i], StringComparison.OrdinalIgnoreCase ) );
			if ( k >= 0 ) world[i] = Turned( take.Frames[frame][k] * import, scale );
			else { var r = rest[i]; world[i] = Matrix.CreateScale( r.Scale ) * Matrix.CreateFromQuaternion( r.Turn ) * Matrix.CreateTranslation( r.At ) * above; }
			Matrix.Invert( above, out var from );
			var local = world[i] * from;
			places[i] = Matrix.Decompose( local, out var s, out var q, out var p ) ? new( p, Quaternion.Normalize( q ), (s.X + s.Y + s.Z) / 3 ) : new( local.Translation, Quaternion.Identity, 1 );
		}
		return places;
	}

	/// <summary>A bone's place without the file's own unit and handedness in its axes: they're turns and an even scale.</summary>
	static Matrix Turned( Matrix m, float scale )
	{
		Vector3 x = new( m.M11, m.M12, m.M13 ), y = new( m.M21, m.M22, m.M23 ), z = new( m.M31, m.M32, m.M33 );
		var size = (x.Length() + y.Length() + z.Length()) / 3 / scale;
		x = Vector3.Normalize( x );
		z = Vector3.Normalize( Vector3.Cross( x, y ) );
		y = Vector3.Cross( z, x );
		// a file in other units has every bone as much bigger: a bone that's drawn grown is only near it
		if ( MathF.Abs( size - 1 ) < 1e-3f ) size = 1;
		return Matrix.CreateScale( size ) * new Matrix( x.X, x.Y, x.Z, 0, y.X, y.Y, y.Z, 0, z.X, z.Y, z.Z, 0, 0, 0, 0, 1 ) * Matrix.CreateTranslation( m.Translation );
	}

	static object[] Transform( Place p ) => [p.At.X, p.At.Y, p.At.Z, p.Scale, p.Turn.X, p.Turn.Y, p.Turn.Z, p.Turn.W];

	static Kv3.Table Skeleton( Kv3.Table t, Func<string, string> find, List<string> leftOut )
	{
		var rig = ReadRig( t, find );
		if ( t["m_additionalSourceFilenames"] is object[] { Length: > 0 } ) leftOut.Add( "additional skeleton files" );
		// the bones that are left out from afar go last there; here they stay where they are
		return new()
		{
			{ "m_boneIDs", rig.Bones }, { "m_parentIndices", rig.Parents.Select( p => (object)(long)p ).ToArray() }, { "m_parentSpaceReferencePose", rig.Reference.Select( p => (object)Transform( p ) ).ToArray() },
			{ "m_numBonesToSampleAtLowLOD", (long)rig.Bones.Length }, { "m_maskDefinitions", t["m_boneMaskSetDefinitions"] ?? Array.Empty<object>() }, { "m_floatChannelSets", t["m_floatChannelSets"] ?? Array.Empty<object>() },
		};
	}

	static Kv3.Table Clip( Kv3.Table t, Func<string, string> find, List<string> leftOut )
	{
		var name = Named( t["m_animationSkeletonName"] );
		if ( Kv3.Parse( File.ReadAllText( Source( find, name ) ) ) is not Kv3.Table rigText ) throw new InvalidDataException( $"{name} is no skeleton" );
		var rig = ReadRig( rigText, find );
		var scale = Number( rigText, "m_flGlobalScale", 1 ) * Number( t, "m_flImportScale", 1 );

		(MeshFile.Take Take, List<Place[]> Frames) Frames( string file, string take, string first, string last )
		{
			var from = Take( Source( find, file ), (int)Number( t, take, 0 ) );
			int At( string key, int otherwise ) => Number( t, key, -1 ) is >= 0 and var f ? (int)f : otherwise;
			var (a, end) = (At( first, 0 ), from.Frames.Length - 1);
			var b = Math.Max( At( last, end ), a );
			// a clip all past the end of its take holds the first frame for as long (Grubs' radio_hold, as s&box compiled it)
			var which = a > end ? Enumerable.Repeat( 0, b - a + 1 ) : Enumerable.Range( a, Math.Min( b, end ) - a + 1 );
			return (from, which.Select( f => Locals( from, f, rig.Bones, rig.Parents, rig.Reference, scale ) ).ToList());
		}
		var (source, frames) = Frames( t["m_sourceFilename"] as string ?? "", "m_nTake", "m_nStartFrame", "m_nEndFrame" );
		if ( t["m_bReverse"] is true ) frames.Reverse();

		var additive = t["m_additiveType"] as string ?? "None";
		var under = additive switch
		{
			"None" => null,
			"RelativeToSkeleton" => rig.Reference,
			"RelativeToFrame" => frames[Math.Clamp( (int)Number( t, "m_nAdditiveBaseFrameIdx", 0 ), 0, frames.Count - 1 )],
			"RelativeToClip" => Frames( t["m_additiveBaseFilename"] as string ?? "", "m_nAdditiveBaseTake", "m_nAdditiveBaseStartFrame", "m_nAdditiveBaseEndFrame" ).Frames is var b ? b[Math.Clamp( (int)Number( t, "m_nAdditiveBaseFrameIdx", 0 ), 0, b.Count - 1 )] : null,
			_ => throw new InvalidDataException( $"additive {additive}" ),
		};
		// what's added: the move, the turn after the one it's on, and how much bigger
		if ( under is not null ) frames = frames.Select( f => f.Select( ( p, i ) => new Place( p.At - under[i].At, Quaternion.Normalize( Quaternion.Inverse( under[i].Turn ) * p.Turn ), p.Scale - under[i].Scale ) ).ToArray() ).ToList();

		foreach ( var (key, what) in new[] { ("m_bSmoothLoop", "loop smoothing"), ("m_bExtractMotion", "root motion"), ("m_bLinearDelta", "a linear delta"), ("m_morphFrameWeights", "morphs"), ("m_alignToClipFilename", "alignment"), ("m_secondaryAnimations", "secondary animations") } )
			if ( t[key] is true or object[] or string { Length: > 0 } ) leftOut.Add( what );
		if ( t["m_events"] is object[] { Length: > 0 } || t["m_eventTracks"] is object[] { Length: > 0 } ) leftOut.Add( "events" );

		// one frame lasts as long as one does
		var fps = Number( t, "m_flImportFrameRate", -1 ) is > 0 and var rate ? rate : source.Fps;
		var duration = Number( t, "m_flDurationOverrideSeconds", -1 ) is >= 0 and var lasts ? lasts : (frames.Count - 1) / fps;
		var (tracks, data, offsets) = Tracks( frames );
		return new()
		{
			{ "m_skeleton", name }, { "m_nNumFrames", (long)frames.Count }, { "m_flDuration", duration }, { "m_bIsAdditive", under is not null }, { "m_bDisableInterpolation", t["m_bDisableInterpolation"] is true },
			{ "m_compressedPoseData", data }, { "m_compressedPoseOffsets", offsets }, { "m_trackCompressionSettings", tracks },
			{ "m_rootMotion", new Kv3.Table { { "m_nNumFrames", (long)frames.Count }, { "m_transforms", frames.Select( _ => (object)Transform( new( default, Quaternion.Identity, 1 ) ) ).ToArray() } } },
		};
	}

	/// <summary>Each bone's settings, every frame's numbers for what moves, and where each frame's start.</summary>
	static (object[] Tracks, object[] Data, object[] Offsets) Tracks( List<Place[]> frames )
	{
		var tracks = new List<object>();
		var moving = new List<Action<Place[], List<object>>>();
		var width = 0L;
		for ( var bone = 0; bone < frames[0].Length; bone++ )
		{
			var i = bone;
			var first = frames[0][i];
			(float Start, float Length) Range( Func<Place, float> of ) { var (a, b) = (frames.Min( f => of( f[i] ) ), frames.Max( f => of( f[i] ) )); return (a, b - a); }
			var (x, y, z, s) = (Range( p => p.At.X ), Range( p => p.At.Y ), Range( p => p.At.Z ), Range( p => p.Scale ));
			var still = MathF.Max( x.Length, MathF.Max( y.Length, z.Length ) ) < 1e-4f;
			var same = s.Length < 1e-4f;
			var faces = frames.All( f => MathF.Abs( Quaternion.Dot( f[i].Turn, first.Turn ) ) > 1 - 1e-7f );
			static Kv3.Table Table( (float Start, float Length) r ) => new() { { "m_flRangeStart", r.Start }, { "m_flRangeLength", r.Length } };
			tracks.Add( new Kv3.Table
			{
				{ "m_translationRangeX", Table( x ) }, { "m_translationRangeY", Table( y ) }, { "m_translationRangeZ", Table( z ) }, { "m_scaleRange", Table( s ) },
				{ "m_bIsRotationStatic", faces }, { "m_bIsTranslationStatic", still }, { "m_bIsScaleStatic", same },
				{ "m_constantRotation", new object[] { first.Turn.X, first.Turn.Y, first.Turn.Z, first.Turn.W } }, { "m_nTrackReadOffset", width },
			} );
			static object Share( float v, (float Start, float Length) r ) => (long)(r.Length > 0 ? MathF.Round( Math.Clamp( (v - r.Start) / r.Length, 0, 1 ) * 65535 ) : 0);
			if ( !faces ) { width += 3; moving.Add( ( f, to ) => { var (a, b, c) = Packed( f[i].Turn ); to.Add( (long)a ); to.Add( (long)b ); to.Add( (long)c ); } ); }
			if ( !still ) { width += 3; moving.Add( ( f, to ) => { to.Add( Share( f[i].At.X, x ) ); to.Add( Share( f[i].At.Y, y ) ); to.Add( Share( f[i].At.Z, z ) ); } ); }
			if ( !same ) { width++; moving.Add( ( f, to ) => to.Add( Share( f[i].Scale, s ) ) ); }
		}
		var data = new List<object>();
		var offsets = new List<object>();
		foreach ( var f in frames ) { offsets.Add( (long)data.Count ); foreach ( var m in moving ) m( f, data ); }
		return (tracks.ToArray(), data.ToArray(), offsets.ToArray());
	}

	/// <summary>A turn in 48 bits: its three smaller parts in 15 each, and which the fourth is in the first two's spare bits.</summary>
	static (ushort, ushort, ushort) Packed( Quaternion q )
	{
		float[] v = [q.X, q.Y, q.Z, q.W];
		var big = 0;
		for ( var i = 1; i < 4; i++ ) if ( MathF.Abs( v[i] ) > MathF.Abs( v[big] ) ) big = i;
		var sign = v[big] < 0 ? -1 : 1;
		var p = Enumerable.Range( 0, 4 ).Where( i => i != big ).Select( i => (int)Math.Clamp( MathF.Round( (v[i] * sign / MathF.Sqrt( 2 ) + 0.5f) * 32767 ), 0, 32767 ) ).ToArray();
		return ((ushort)(p[0] | big >> 1 << 15), (ushort)(p[1] | (big & 1) << 15), (ushort)p[2]);
	}
}
