using System.Text;

namespace ShimContent;

using Vector2 = System.Numerics.Vector2;
using Vector3 = System.Numerics.Vector3;
using Vector4 = System.Numerics.Vector4;
using Quaternion = System.Numerics.Quaternion;
using Matrix = System.Numerics.Matrix4x4;

/// <summary>
/// Valve's own mesh file (DMX, "encoding binary 9 format model 22") as a MeshFile: its meshes and where they are. Its
/// skins aren't read.
/// </summary>
static class DmxFile
{
	sealed class Element { public string Type, Name; public readonly Dictionary<string, object> Values = new(); public object this[string key] => Values.GetValueOrDefault( key ); }

	public static MeshFile Read( string path )
	{
		using var r = new BinaryReader( new MemoryStream( File.ReadAllBytes( path ) ) );
		string Inline() { var b = new List<byte>(); while ( r.ReadByte() is var c && c != 0 ) b.Add( c ); return Encoding.UTF8.GetString( b.ToArray() ); }
		var header = Inline();
		if ( !header.Contains( "encoding binary 9 " ) ) throw new InvalidDataException( $"{Path.GetFileName( path )}: DMX of another encoding ({header.Trim()})" );

		string[] strings = null;
		Element[] elements = null;
		Vector3 Three() => new( r.ReadSingle(), r.ReadSingle(), r.ReadSingle() );
		object One( int type, bool inArray ) => type switch
		{
			1 => r.ReadInt32() is var i && i >= 0 ? elements?[i] : i == -2 ? Inline() : null,
			2 => r.ReadInt32(),
			3 => r.ReadSingle(),
			4 => r.ReadByte() != 0,
			5 => inArray || strings is null ? Inline() : strings[r.ReadInt32()],
			6 => r.ReadBytes( r.ReadInt32() ),
			7 or 8 => r.ReadInt32(),
			9 => new Vector2( r.ReadSingle(), r.ReadSingle() ),
			10 or 12 => Three(),
			11 or 13 => new Vector4( r.ReadSingle(), r.ReadSingle(), r.ReadSingle(), r.ReadSingle() ),
			14 => r.ReadBytes( 64 ),
			15 => r.ReadUInt64(),
			16 => r.ReadByte(),
			_ => throw new InvalidDataException( $"{Path.GetFileName( path )}: a DMX value of type {type}" ),
		};
		object Value()
		{
			var type = (int)r.ReadByte();
			if ( type <= 32 ) return One( type, false );
			var many = new object[r.ReadInt32()];
			for ( var i = 0; i < many.Length; i++ ) many[i] = One( type - 32, true );
			return many;
		}

		for ( var prefixes = r.ReadInt32(); prefixes > 0; prefixes-- )
			for ( var n = r.ReadInt32(); n > 0; n-- ) { Inline(); Value(); }
		var words = new string[r.ReadInt32()];
		for ( var i = 0; i < words.Length; i++ ) words[i] = Inline();
		strings = words;
		elements = new Element[r.ReadInt32()];
		for ( var i = 0; i < elements.Length; i++ )
		{
			elements[i] = new() { Type = strings[r.ReadInt32()], Name = strings[r.ReadInt32()] };
			r.ReadBytes( 16 );
		}
		foreach ( var e in elements )
			for ( var n = r.ReadInt32(); n > 0; n-- ) { var key = strings[r.ReadInt32()]; e.Values[key] = Value(); }

		// its nodes from the model down, each where its transform puts it in its parent
		var root = elements[0];
		var model = root["skeleton"] as Element ?? root["model"] as Element ?? throw new InvalidDataException( $"{Path.GetFileName( path )}: a DMX without a model" );
		var (nodes, meshes) = (new List<MeshFile.Node>(), new List<MeshFile.Mesh>());
		void Node( Element e, int parent )
		{
			var t = e["transform"] as Element;
			var at = t?["position"] is Vector3 p ? p : default;
			var turned = t?["orientation"] is Vector4 q ? new Quaternion( q.X, q.Y, q.Z, q.W ) : Quaternion.Identity;
			var world = Matrix.CreateScale( t?["scale"] is float s ? s : 1 ) * Matrix.CreateFromQuaternion( turned ) * Matrix.CreateTranslation( at ) * (parent >= 0 ? nodes[parent].World : Matrix.Identity);
			var here = nodes.Count;
			nodes.Add( new( e.Name, parent, e.Type == "DmeJoint", world ) );
			if ( e["shape"] is Element { Type: "DmeMesh" } mesh ) meshes.Add( Mesh( mesh, here, world ) );
			foreach ( var c in (e["children"] as object[] ?? []).OfType<Element>() ) Node( c, here );
		}
		Node( model, -1 );
		// in the engine's own space already: x forward, y to the side, z up
		return new() { Front = 0, Right = 2, Up = 4, Nodes = nodes.ToArray(), Meshes = meshes.ToArray() };
	}

	static MeshFile.Mesh Mesh( Element e, int node, Matrix world )
	{
		var data = e["bindState"] as Element ?? e["currentState"] as Element ?? (e["baseStates"] as object[])?.OfType<Element>().FirstOrDefault() ?? throw new InvalidDataException( "a DMX mesh without its vertices" );
		T[] Many<T>( string key ) => (data[key] as object[] ?? []).OfType<T>().ToArray();
		var (points, pointAt) = (Many<Vector3>( "position$0" ), Many<int>( "position$0Indices" ));
		var (normals, normalAt) = (Many<Vector3>( "normal$0" ), Many<int>( "normal$0Indices" ));
		var (uvs, uvAt) = (Many<Vector2>( "texcoord$0" ), Many<int>( "texcoord$0Indices" ));
		var (blends, blendAt) = (Many<Vector4>( "VertexPaintBlendParams$0" ), Many<int>( "VertexPaintBlendParams$0Indices" ));
		var (tints, tintAt) = (Many<Vector4>( "VertexPaintTintColor$0" ), Many<int>( "VertexPaintTintColor$0Indices" ));
		static uint Bytes( Vector4 v ) { static uint B( float f ) => (uint)MathF.Round( Math.Clamp( f, 0, 1 ) * 255 ); return B( v.X ) | B( v.Y ) << 8 | B( v.Z ) << 16 | B( v.W ) << 24; }
		var flipped = data["flipVCoordinates"] is true;
		MeshFile.Corner At( int i )
		{
			var uv = uvAt.Length > i ? uvs[uvAt[i]] : default;
			return new( pointAt[i], normalAt.Length > i ? normals[normalAt[i]] : Vector3.UnitZ, flipped ? uv : new( uv.X, 1 - uv.Y ), blendAt.Length > i ? Bytes( blends[blendAt[i]] ) : 0, tintAt.Length > i ? Bytes( tints[tintAt[i]] ) : uint.MaxValue );
		}

		var (materials, triangles) = (new List<(string, string)>(), new List<(int, MeshFile.Corner, MeshFile.Corner, MeshFile.Corner)>());
		foreach ( var set in (e["faceSets"] as object[] ?? []).OfType<Element>() )
		{
			materials.Add( ((set["material"] as Element)?["mtlName"] as string ?? "", "") );
			var face = new List<int>();
			foreach ( var i in (set["faces"] as object[] ?? []).OfType<int>() )
			{
				if ( i >= 0 ) { face.Add( i ); continue; }
				for ( var k = 1; k + 1 < face.Count; k++ ) triangles.Add( (materials.Count - 1, At( face[0] ), At( face[k] ), At( face[k + 1] )) );
				face.Clear();
			}
		}
		return new() { Node = node, World = world, Materials = materials.ToArray(), Points = points, Painted = blendAt.Length + tintAt.Length > 0, Clusters = [], Triangles = triangles.ToArray() };
	}
}
