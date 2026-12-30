using System.Text;

namespace ShimContent;

using Vector2 = System.Numerics.Vector2;
using Vector3 = System.Numerics.Vector3;
using Vector4 = System.Numerics.Vector4;

/// <summary>
/// A model whose source is only primitives (RenderPrimitiveBox, Plane, Sphere: the engine's own models/dev/box), compiled.
/// A model made of a mesh file (FBX, DMX) isn't: s&amp;box imports those natively.
/// </summary>
static class Models
{
	const string Positions = "POSITION";
	const int Stride = 48;

	sealed class Mesh
	{
		public string Material;
		public readonly List<(Vector3 Position, Vector3 Normal, Vector4 Tangent, Vector2 Uv)> Vertices = new();
		public readonly List<int> Indices = new();

		/// <summary>A grid of <paramref name="u"/> by <paramref name="v"/> cells, each point where <paramref name="at"/> says; its triangles face along the normal.</summary>
		public void Grid( int u, int v, Func<float, float, (Vector3, Vector3, Vector4, Vector2)> at )
		{
			var first = Vertices.Count;
			for ( var j = 0; j <= v; j++ )
				for ( var i = 0; i <= u; i++ ) Vertices.Add( at( i / (float)u, j / (float)v ) );
			for ( var j = 0; j < v; j++ )
			{
				for ( var i = 0; i < u; i++ )
				{
					var a = first + j * (u + 1) + i;
					Triangle( a, a + 1, a + u + 2 );
					Triangle( a, a + u + 2, a + u + 1 );
				}
			}
		}

		void Triangle( int a, int b, int c )
		{
			var (p, q, r) = (Vertices[a], Vertices[b], Vertices[c]);
			var n = Vector3.Cross( q.Position - p.Position, r.Position - p.Position );
			if ( n.LengthSquared() < 1e-9f ) return; // a sphere's pole
			// counter-clockwise from the side its normal is on
			if ( Vector3.Dot( n, p.Normal + q.Normal + r.Normal ) < 0 ) (b, c) = (c, b);
			Indices.AddRange( [a, b, c] );
		}
	}

	/// <summary>The model compiled, or null and why not.</summary>
	public static byte[] Compile( string path, string text, out string refused )
	{
		var meshes = new List<Mesh>();
		refused = null;
		var root = (Kv3.Parse( text ) as Kv3.Table)?["rootNode"] as Kv3.Table;
		if ( root is null ) { refused = "no rootNode"; return null; }
		refused = Read( root, meshes );
		if ( refused is null && meshes.Count == 0 ) refused = "no render meshes";
		return refused is null ? Write( path, meshes ) : null;
	}

	static string Read( Kv3.Table node, List<Mesh> meshes )
	{
		foreach ( var child in (node["children"] as object[] ?? []).OfType<Kv3.Table>() )
		{
			var kind = child["_class"] as string;
			switch ( kind )
			{
				case "RenderMeshList":
					if ( Read( child, meshes ) is { } inside ) return inside;
					break;
				case "RenderPrimitiveBox": meshes.Add( Box( child ) ); break;
				case "RenderPrimitivePlane": meshes.Add( Plane( child ) ); break;
				case "RenderPrimitiveSphere": meshes.Add( Sphere( child ) ); break;
				default: return $"a {kind}, which isn't a primitive";
			}
		}
		return null;
	}

	static float Number( Kv3.Table t, string key, float otherwise ) => t[key] is { } v and (long or double) ? Convert.ToSingle( v ) : otherwise;
	static int Count( Kv3.Table t, string key, int otherwise ) => Math.Clamp( (int)Number( t, key, otherwise ), 1, 256 );
	static Vector3 Vector( Kv3.Table t, string key, Vector3 otherwise ) => t[key] is object[] { Length: >= 3 } v ? new( Convert.ToSingle( v[0] ), Convert.ToSingle( v[1] ), Convert.ToSingle( v[2] ) ) : otherwise;

	static Mesh New( Kv3.Table t ) => new() { Material = t["material_name"] as string ?? "" };

	static Mesh Box( Kv3.Table t )
	{
		var m = New( t );
		var size = Vector( t, "dimensions", new( 50 ) ) / 2;
		var (origin, inside) = (Vector( t, "origin", default ), t["invert"] is true ? -1f : 1f);
		var uv = new Vector2( Number( t, "max_u", 1 ), Number( t, "max_v", 1 ) );
		int[] segments = [Count( t, "segments_x", 1 ), Count( t, "segments_y", 1 ), Count( t, "segments_z", 1 )];
		// each face: its normal, the way u goes, the way v goes
		foreach ( var (n, right, down) in new[]
		{
			(Vector3.UnitX, Vector3.UnitY, -Vector3.UnitZ), (-Vector3.UnitX, -Vector3.UnitY, -Vector3.UnitZ),
			(Vector3.UnitY, -Vector3.UnitX, -Vector3.UnitZ), (-Vector3.UnitY, Vector3.UnitX, -Vector3.UnitZ),
			(Vector3.UnitZ, Vector3.UnitX, -Vector3.UnitY), (-Vector3.UnitZ, Vector3.UnitX, Vector3.UnitY),
		} )
		{
			int Along( Vector3 axis ) => segments[axis.X != 0 ? 0 : axis.Y != 0 ? 1 : 2];
			var tangent = Tangent( n * inside, right, down );
			m.Grid( Along( right ), Along( down ), ( u, v ) => (origin + size * (n + right * (u * 2 - 1) + down * (v * 2 - 1)), n * inside, tangent, new Vector2( u, v ) * uv) );
		}
		return m;
	}

	static Mesh Plane( Kv3.Table t )
	{
		var m = New( t );
		var (w, h, origin) = (Number( t, "width", 100 ) / 2, Number( t, "height", 100 ) / 2, Vector( t, "origin", default ));
		var uv = new Vector2( Number( t, "max_u", 1 ), Number( t, "max_v", 1 ) );
		var tangent = Tangent( Vector3.UnitZ, Vector3.UnitX, -Vector3.UnitY );
		m.Grid( Count( t, "segments_x", 1 ), Count( t, "segments_y", 1 ), ( u, v ) => (origin + new Vector3( w * (u * 2 - 1), h * (1 - v * 2), 0 ), Vector3.UnitZ, tangent, new Vector2( u, v ) * uv) );
		return m;
	}

	static Mesh Sphere( Kv3.Table t )
	{
		var m = New( t );
		var (radius, origin) = (Number( t, "radius", Number( t, "dimensions", 64 ) / 2 ), Vector( t, "origin", default ));
		var uv = new Vector2( Number( t, "max_u", 1 ), Number( t, "max_v", 1 ) );
		m.Grid( Count( t, "segments_u", 32 ), Count( t, "segments_v", 16 ), ( u, v ) =>
		{
			var (a, b) = (u * MathF.Tau, v * MathF.PI);
			var n = new Vector3( MathF.Cos( a ) * MathF.Sin( b ), MathF.Sin( a ) * MathF.Sin( b ), MathF.Cos( b ) );
			var right = new Vector3( -MathF.Sin( a ), MathF.Cos( a ), 0 );
			var down = new Vector3( MathF.Cos( a ) * MathF.Cos( b ), MathF.Sin( a ) * MathF.Cos( b ), -MathF.Sin( b ) );
			return (origin + n * radius, n, Tangent( n, right, down ), new Vector2( u, v ) * uv);
		} );
		return m;
	}

	/// <summary>The tangent along u, and which side v is on.</summary>
	static Vector4 Tangent( Vector3 n, Vector3 right, Vector3 down ) => new( right, Vector3.Dot( Vector3.Cross( n, right ), down ) < 0 ? -1 : 1 );

	static object[] List( Vector3 v ) => [v.X, v.Y, v.Z];

	static byte[] Write( string path, List<Mesh> meshes )
	{
		var file = new Resource( 1 );
		var embedded = new List<object>();
		for ( var i = 0; i < meshes.Count; i++ )
		{
			var m = meshes[i];
			var buffers = file.Add( "MBUF", Buffers( m ) );
			var min = m.Vertices.Aggregate( new Vector3( float.MaxValue ), ( a, v ) => Vector3.Min( a, v.Position ) );
			var max = m.Vertices.Aggregate( new Vector3( float.MinValue ), ( a, v ) => Vector3.Max( a, v.Position ) );
			var binding = new Kv3.Table { { "m_hBuffer", 0 }, { "m_nBindOffsetBytes", 0 } };
			var draw = new Kv3.Table
			{
				{ "m_nPrimitiveType", "RENDER_PRIM_TRIANGLES" }, { "m_nBaseVertex", 0 }, { "m_nVertexCount", m.Vertices.Count },
				{ "m_nStartIndex", 0 }, { "m_nIndexCount", m.Indices.Count }, { "m_nInstanceCount", 0 }, { "m_flUvDensity", UvDensity( m ) },
				{ "m_vTintColor", new object[] { 1.0, 1.0, 1.0 } }, { "m_flAlpha", 1.0 }, { "m_material", m.Material },
				{ "m_vertexBuffers", new object[] { binding } }, { "m_indexBuffer", binding }, { "m_CullDataIndex", -1 }, { "m_nMeshID", i },
			};
			var data = file.Add( "MDAT", Kv3.Write( new Kv3.Table
			{
				{ "m_sceneObjects", new object[] { new Kv3.Table { { "m_vMinBounds", List( min ) }, { "m_vMaxBounds", List( max ) }, { "m_drawCalls", new object[] { draw } } } } },
				{ "m_hitboxsets", Array.Empty<object>() }, { "m_attachments", Array.Empty<object>() },
			} ) );
			embedded.Add( new Kv3.Table { { "name", $"mesh{i}" }, { "mesh_index", i }, { "data_block", data }, { "vbib_block", buffers } } );
		}
		file.Add( "CTRL", Kv3.Write( new Kv3.Table { { "embedded_meshes", embedded.ToArray() } } ) );
		file.Add( "DATA", Kv3.Write( new Kv3.Table
		{
			{ "m_name", path }, { "m_modelInfo", new Kv3.Table { { "m_nFlags", 0 }, { "m_keyValueText", "" } } },
			{ "m_refMeshes", meshes.Select( _ => (object)"" ) }, { "m_refMeshGroupMasks", meshes.Select( _ => (object)1 ) }, { "m_refLODGroupMasks", meshes.Select( _ => (object)255 ) },
			{ "m_lodGroupSwitchDistances", new object[] { 0.0 } }, { "m_meshGroups", new object[] { "default" } }, { "m_nDefaultMeshGroupMask", 1 },
			{ "m_materialGroups", new object[] { new Kv3.Table { { "m_name", "default" }, { "m_materials", meshes.Select( m => m.Material ).Distinct() } } } },
			{ "m_refPhysicsData", Array.Empty<object>() },
		} ) );
		return file.ToArray();
	}

	/// <summary>How much of the texture a unit covers, for choosing its mip to stream: the most any edge has.</summary>
	static double UvDensity( Mesh m )
	{
		var most = 0f;
		for ( var i = 0; i + 1 < m.Indices.Count; i++ )
		{
			var (a, b) = (m.Vertices[m.Indices[i]], m.Vertices[m.Indices[i + 1]]);
			var length = Vector3.Distance( a.Position, b.Position );
			if ( length > 1e-3f ) most = MathF.Max( most, Vector2.Distance( a.Uv, b.Uv ) / length );
		}
		return most > 0 ? 1 / most : 1;
	}

	/// <summary>The MBUF block (VBIBBlockHeader_t, as sbox-public's VmdlWriter lays it out): offsets from where each is written.</summary>
	static byte[] Buffers( Mesh m )
	{
		(string Name, uint Format, int Offset)[] fields = [(Positions, 6, 0), ("NORMAL", 6, 12), ("TANGENT", 2, 24), ("TEXCOORD", 16, 40)]; // DXGI's numbers
		const int vertexHeader = 16, indexHeader = vertexHeader + 24, fieldsAt = indexHeader + 24;
		var verticesAt = fieldsAt + fields.Length * 56;
		var indicesAt = verticesAt + m.Vertices.Count * Stride;
		var file = new MemoryStream();
		var w = new BinaryWriter( file );
		void Array( int target, int count ) { w.Write( target - (int)file.Position ); w.Write( count ); }
		Array( vertexHeader, 1 );
		Array( indexHeader, 1 );
		w.Write( m.Vertices.Count );
		w.Write( Stride );
		Array( fieldsAt, fields.Length );
		Array( verticesAt, m.Vertices.Count * Stride );
		w.Write( m.Indices.Count );
		w.Write( 4 );
		w.Write( 0L );
		Array( indicesAt, m.Indices.Count * 4 );
		foreach ( var (name, format, offset) in fields )
		{
			var text = new byte[32];
			Encoding.ASCII.GetBytes( name, text );
			w.Write( text );
			w.Write( 0 );
			w.Write( format );
			w.Write( offset );
			w.Write( 0 );
			w.Write( 0 );
			w.Write( 0 );
		}
		foreach ( var (p, n, t, uv) in m.Vertices )
			foreach ( var f in new[] { p.X, p.Y, p.Z, n.X, n.Y, n.Z, t.X, t.Y, t.Z, t.W, uv.X, uv.Y } ) w.Write( f );
		foreach ( var i in m.Indices ) w.Write( i );
		return file.ToArray();
	}
}
