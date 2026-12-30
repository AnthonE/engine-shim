using System.Runtime.InteropServices;
using System.Text;

namespace ShimContent;

using Vector2 = System.Numerics.Vector2;
using Vector3 = System.Numerics.Vector3;
using Matrix = System.Numerics.Matrix4x4;

/// <summary>A mesh file (FBX, OBJ) as mesh.c gives it: its nodes, and the meshes on them, in the file's own coordinates.</summary>
sealed class MeshFile
{
	public sealed record Node( string Name, int Parent, bool Bone, Matrix World );
	/// <summary>A bone that moves a mesh: its node, and the mesh's own space to the bone's when they were bound.</summary>
	public sealed record Cluster( int Node, Matrix ToBone );
	/// <summary>A corner of a triangle; Blend and Tint are what's painted there, a byte a channel (nothing, and white, where nothing is).</summary>
	public readonly record struct Corner( int Point, Vector3 Normal, Vector2 Uv, uint Blend = 0, uint Tint = uint.MaxValue );
	public sealed class Mesh
	{
		public int Node;
		public Matrix World;
		/// <summary>What it wears: each one's name, and the image its colour comes from ("" for none).</summary>
		public (string Name, string Texture)[] Materials;
		public Vector3[] Points;
		/// <summary>Whether it was painted on: its corners' Blend and Tint are its own.</summary>
		public bool Painted;
		public Cluster[] Clusters;
		/// <summary>Each point's bones (by cluster) and how much of it they move, the most first.</summary>
		public (int Cluster, float Weight)[][] Weights;
		/// <summary>Each triangle's material, and its three corners.</summary>
		public (int Material, Corner A, Corner B, Corner C)[] Triangles;
	}

	/// <summary>Its axes, 0 to 5, as ufbx numbers them: +x, -x, +y, -y, +z, -z.</summary>
	public int Up, Front, Right;
	public Node[] Nodes;
	public Mesh[] Meshes;

	[DllImport( "shimmesh" )] static extern IntPtr shim_mesh_read( [MarshalAs( UnmanagedType.LPUTF8Str )] string path, out int length, byte[] error, int size );
	[DllImport( "shimmesh" )] static extern void shim_mesh_free( IntPtr p );

	public static MeshFile Read( string path )
	{
		var error = new byte[512];
		var p = shim_mesh_read( path, out var length, error, error.Length );
		if ( p == IntPtr.Zero ) throw new InvalidDataException( $"{Path.GetFileName( path )}: {Encoding.UTF8.GetString( error ).TrimEnd( '\0' )}" );
		var bytes = new byte[length];
		Marshal.Copy( p, bytes, 0, length );
		shim_mesh_free( p );
		using var r = new BinaryReader( new MemoryStream( bytes ) );

		string String() => Encoding.UTF8.GetString( r.ReadBytes( r.ReadInt32() ) );
		Vector3 Vector() => new( r.ReadSingle(), r.ReadSingle(), r.ReadSingle() );
		Matrix Transform() { var (x, y, z, o) = (Vector(), Vector(), Vector(), Vector()); return new( x.X, x.Y, x.Z, 0, y.X, y.Y, y.Z, 0, z.X, z.Y, z.Z, 0, o.X, o.Y, o.Z, 1 ); }
		T[] Many<T>( Func<T> one ) { var list = new T[r.ReadInt32()]; for ( var i = 0; i < list.Length; i++ ) list[i] = one(); return list; }

		var file = new MeshFile { Up = r.ReadInt32(), Front = r.ReadInt32(), Right = r.ReadInt32() };
		file.Nodes = Many( () => new Node( String(), r.ReadInt32(), r.ReadInt32() != 0, Transform() ) );
		file.Meshes = Many( () =>
		{
			var m = new Mesh { Node = r.ReadInt32(), World = Transform(), Materials = Many( () => (String(), String()) ), Points = Many( Vector ), Clusters = Many( () => new Cluster( r.ReadInt32(), Transform() ) ) };
			if ( m.Clusters.Length > 0 )
			{
				m.Weights = new (int, float)[m.Points.Length][];
				for ( var i = 0; i < m.Weights.Length; i++ ) m.Weights[i] = Many( () => (r.ReadInt32(), r.ReadSingle()) );
			}
			Corner Corner() => new( r.ReadInt32(), Vector(), new( r.ReadSingle(), r.ReadSingle() ) );
			m.Triangles = Many( () => (r.ReadInt32(), Corner(), Corner(), Corner()) );
			return m;
		} );
		return file;
	}
}
