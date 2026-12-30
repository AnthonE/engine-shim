using System.Text;

namespace ShimContent;

using Vector2 = System.Numerics.Vector2;
using Vector3 = System.Numerics.Vector3;
using Vector4 = System.Numerics.Vector4;
using Matrix = System.Numerics.Matrix4x4;
using Quaternion = System.Numerics.Quaternion;

/// <summary>
/// A model's source (.vmdl) compiled: its meshes, from mesh files (MeshFile) or primitives, on their skeleton, with its
/// materials, body groups, levels of detail, attachments and collision. s&amp;box does this natively; what's here was
/// measured against models it compiled.
/// Left out, each said: animation, hitboxes and what else a model's children name that isn't read here. Levels of detail it
/// would simplify are the whole mesh; an FBX's vertex colours and second uvs aren't kept; a hull is points on its outside.
/// </summary>
sealed class Models
{
	readonly record struct Vertex( Vector3 Position, Vector3 Normal, Vector2 Uv, uint Bones, uint Weights, uint Blend = 0, uint Tint = uint.MaxValue );

	sealed class Bone { public string Name; public Bone Parent; public Matrix World; public bool Keep; }

	sealed class Mesh
	{
		public string Name;
		public readonly List<Vertex> Vertices = new();
		public readonly List<Bone> Bones = new();
		public readonly Dictionary<string, List<int>> Indices = new(); // by material
		public int Influences = 1;
		public bool Painted;
		readonly Dictionary<Vertex, int> known = new();

		public int Add( Vertex v )
		{
			if ( known.TryGetValue( v, out var at ) ) return at;
			Vertices.Add( v );
			return known[v] = Vertices.Count - 1;
		}

		public int BoneIndex( Bone b )
		{
			var at = Bones.IndexOf( b );
			if ( at >= 0 ) return at;
			Bones.Add( b );
			return Bones.Count - 1;
		}

		public void Triangle( string material, Vertex a, Vertex b, Vertex c )
		{
			var n = Vector3.Cross( b.Position - a.Position, c.Position - a.Position );
			if ( n.LengthSquared() < 1e-14f ) return; // a sphere's pole
			if ( !Indices.TryGetValue( material, out var list ) ) Indices[material] = list = new();
			list.AddRange( [Add( a ), Add( b ), Add( c )] );
		}

		/// <summary>A grid of <paramref name="u"/> by <paramref name="v"/> cells, each point where <paramref name="at"/> says; its triangles face along the normal.</summary>
		public void Grid( string material, int u, int v, Func<float, float, Vertex> at )
		{
			void Facing( Vertex a, Vertex b, Vertex c )
			{
				if ( Vector3.Dot( Vector3.Cross( b.Position - a.Position, c.Position - a.Position ), a.Normal + b.Normal + c.Normal ) < 0 ) (b, c) = (c, b);
				Triangle( material, a, b, c );
			}
			for ( var j = 0; j < v; j++ )
			{
				for ( var i = 0; i < u; i++ )
				{
					Vertex At( int x, int y ) => at( (i + x) / (float)u, (j + y) / (float)v );
					Facing( At( 0, 0 ), At( 1, 0 ), At( 1, 1 ) );
					Facing( At( 0, 0 ), At( 1, 1 ), At( 0, 1 ) );
				}
			}
		}
	}

	readonly string path;
	readonly Func<string, string> find;
	readonly Func<string, string, string> findMaterial;
	readonly Dictionary<string, MeshFile> files = new();
	readonly List<Mesh> meshes = new();
	readonly List<Bone> bones = new();
	readonly List<Kv3.Table> attachments = new(), lods = new(), bodyGroups = new(), shapes = new(), materialGroups = new();
	readonly Dictionary<string, string> remaps = new( StringComparer.OrdinalIgnoreCase );
	string globalMaterial;
	float scale = 1;

	/// <summary>What the source asks for that isn't in what was compiled.</summary>
	public readonly SortedSet<string> LeftOut = new();
	/// <summary>The materials it wears, its other groups' too.</summary>
	public readonly HashSet<string> Materials = new( StringComparer.OrdinalIgnoreCase );

	/// <param name="path">the model's own (models/x.vmdl)</param>
	/// <param name="find">a file's place on disk from its path in the game, or null</param>
	/// <param name="findMaterial">the material of a name nothing maps (its file's name), nearest the model; or null</param>
	public Models( string path, Func<string, string> find, Func<string, string, string> findMaterial ) => (this.path, this.find, this.findMaterial) = (path, find, findMaterial);

	/// <summary>The model compiled; throws InvalidDataException with why not.</summary>
	public byte[] Compile( string text )
	{
		if ( (Kv3.Parse( text ) as Kv3.Table)?["rootNode"] is not Kv3.Table root ) throw new InvalidDataException( "no rootNode" );
		if ( root["base_model_name"] is string { Length: > 0 } on ) throw new InvalidDataException( $"made on another model ({on})" );
		if ( root["anim_graph_name"] is string { Length: > 0 } ) LeftOut.Add( "its animation graph" );

		// what the meshes need first, whatever the order they're written in
		var all = Children( root ).ToList();
		foreach ( var list in all ) Settings( list );
		foreach ( var list in all.Where( x => Class( x ) == "RenderMeshList" ) )
			foreach ( var mesh in Children( list ) ) meshes.Add( Read( mesh ) );
		meshes.RemoveAll( m => m.Vertices.Count == 0 );
		if ( meshes.Count == 0 ) throw new InvalidDataException( "no render meshes" );
		return Write();
	}

	static string Class( Kv3.Table t ) => t["_class"] as string;
	static IEnumerable<Kv3.Table> Children( Kv3.Table t ) => (t["children"] as object[] ?? []).OfType<Kv3.Table>().Where( c => c["disabled"] is not true ).SelectMany( c => Class( c ) == "Folder" ? Children( c ) : [c] );
	static float Number( Kv3.Table t, string key, float otherwise ) => t[key] is { } v and (long or double) ? Convert.ToSingle( v ) : otherwise;
	static int Count( Kv3.Table t, string key, int otherwise ) => Math.Clamp( (int)Number( t, key, otherwise ), 1, 256 );
	static Vector3 Vector( Kv3.Table t, string key, Vector3 otherwise = default ) => t[key] is object[] { Length: >= 3 } v ? new( Convert.ToSingle( v[0] ), Convert.ToSingle( v[1] ), Convert.ToSingle( v[2] ) ) : otherwise;
	static string Text( Kv3.Table t, string key ) => t[key] as string ?? "";
	static IEnumerable<string> Texts( Kv3.Table t, string key ) => (t[key] as object[] ?? []).OfType<string>();
	static object[] List( Vector3 v ) => [v.X, v.Y, v.Z];
	static object[] List( Quaternion q ) => [q.X, q.Y, q.Z, q.W];
	static string Slashes( string p ) => p.Replace( '\\', '/' ).ToLowerInvariant();

	/// <summary>Source's angles: pitch about y, yaw about z, roll about x, roll first.</summary>
	static Quaternion Angles( Vector3 a )
	{
		static Quaternion About( Vector3 axis, float degrees ) => Quaternion.CreateFromAxisAngle( axis, degrees * MathF.PI / 180 );
		return About( Vector3.UnitZ, a.Y ) * About( Vector3.UnitY, a.X ) * About( Vector3.UnitX, a.Z );
	}
	static Matrix Placed( Vector3 angles, Vector3 origin ) => Matrix.CreateFromQuaternion( Angles( angles ) ) * Matrix.CreateTranslation( origin );

	void Settings( Kv3.Table list )
	{
		switch ( Class( list ) )
		{
			case "RenderMeshList": break;
			case "MaterialGroupList":
				foreach ( var g in Children( list ) )
				{
					if ( Class( g ) == "MaterialGroup" ) { materialGroups.Add( g ); continue; }
					foreach ( var r in (g["remaps"] as object[] ?? []).OfType<Kv3.Table>() ) remaps[Text( r, "from" )] = Slashes( Text( r, "to" ) );
					if ( g["use_global_default"] is true && Text( g, "global_default_material" ) is { Length: > 0 } one ) globalMaterial = Slashes( one );
				}
				break;
			case "ModelModifierList":
				foreach ( var m in Children( list ) )
				{
					if ( Class( m ) != "ModelModifier_ScaleAndMirror" ) { LeftOut.Add( Class( m ) ); continue; }
					if ( m["mirror_x"] is true || m["mirror_y"] is true || m["mirror_z"] is true ) LeftOut.Add( "its mirroring" );
					scale *= Number( m, "scale", 1 );
				}
				break;
			case "Skeleton": foreach ( var b in Children( list ) ) Declare( b, null ); break;
			case "BoneMarkupList": foreach ( var b in Children( list ) ) if ( b["do_not_discard"] is true ) kept.Add( Text( b, "target_bone" ) ); break;
			case "AttachmentList": attachments.AddRange( Children( list ) ); break;
			case "LODGroupList": lods.AddRange( Children( list ) ); break;
			case "BodyGroupList": bodyGroups.AddRange( Children( list ) ); break;
			case "PhysicsShapeList": shapes.AddRange( Children( list ) ); break;
			default: LeftOut.Add( Class( list ) ); break;
		}
	}

	readonly HashSet<string> kept = new( StringComparer.OrdinalIgnoreCase );

	void Declare( Kv3.Table t, Bone parent )
	{
		if ( Class( t ) != "Bone" ) { LeftOut.Add( Class( t ) ); return; }
		var bone = AddBone( Text( t, "name" ), parent, Placed( Vector( t, "angles" ), Vector( t, "origin" ) ) * (parent?.World ?? Matrix.Identity) );
		if ( t["do_not_discard"] is true ) bone.Keep = true;
		foreach ( var c in Children( t ) ) Declare( c, bone );
	}

	Bone FindBone( string name ) => bones.Find( b => b.Name.Equals( name, StringComparison.OrdinalIgnoreCase ) );

	Bone AddBone( string name, Bone parent, Matrix world )
	{
		if ( FindBone( name ) is { } known ) return known;
		bones.Add( new Bone { Name = name, Parent = parent, World = world } );
		return bones[^1];
	}

	/// <summary>A name as models know it: without its namespace, and with nothing a name can't have.</summary>
	internal static string Plain( string name ) => string.Concat( name[(name.LastIndexOf( ':' ) + 1)..].Select( c => char.IsLetterOrDigit( c ) ? c : '_' ) );

	/// <summary>
	/// The material a mesh file's stands for: the one its name is mapped to, else the one named as its image is
	/// (materials\girder_color.psd: girder.vmat), else the one of its own name.
	/// </summary>
	string MaterialFor( string name, string texture )
	{
		string Remapped()
		{
			if ( globalMaterial is not null ) return globalMaterial;
			if ( name.EndsWith( ".vmat", StringComparison.OrdinalIgnoreCase ) ) return remaps.GetValueOrDefault( Slashes( name ), Slashes( name ) );
			foreach ( var n in new[] { name + ".vmat", name[(name.LastIndexOf( ':' ) + 1)..] + ".vmat", name } )
				if ( remaps.TryGetValue( n, out var to ) ) return to;
			var image = Path.GetFileNameWithoutExtension( texture.Replace( '\\', '/' ) );
			if ( image.Length > 0 && findMaterial( path, System.Text.RegularExpressions.Regex.Replace( image, "_(color|diffuse|albedo|basecolor)$", "", System.Text.RegularExpressions.RegexOptions.IgnoreCase ) ) is { } shown ) return shown;
			// Blender numbers a second material of a name: backdrop_dirt.003
			return findMaterial( path, name ) ?? findMaterial( path, System.Text.RegularExpressions.Regex.Replace( name, @"\.\d{3}$", "" ) );
		}
		var m = Remapped();
		if ( m is null ) { LeftOut.Add( $"a material for \"{name}\"" ); m = "materials/default.vmat"; }
		Materials.Add( m );
		return m;
	}

	MeshFile File( string name )
	{
		name = Slashes( name.Replace( "\\\\", "/" ) );
		if ( files.TryGetValue( name, out var known ) ) return known;
		if ( find( name ) is not { } at ) throw new InvalidDataException( $"its {name} isn't there" );
		return files[name] = Path.GetExtension( name ) == ".dmx" ? DmxFile.Read( at ) : MeshFile.Read( at );
	}

	/// <summary>
	/// A file's space to a model's: what it calls front is x, right y and up z. Its units are taken as they are (inches,
	/// whatever the file says).
	/// </summary>
	internal static Matrix Axes( MeshFile f )
	{
		static Vector3 Axis( int a ) => (a / 2 == 0 ? Vector3.UnitX : a / 2 == 1 ? Vector3.UnitY : Vector3.UnitZ) * (a % 2 == 0 ? 1 : -1);
		var (x, y, z) = (Axis( f.Front ), Axis( f.Right ), Axis( f.Up ));
		return new( x.X, y.X, z.X, 0, x.Y, y.Y, z.Y, 0, x.Z, y.Z, z.Z, 0, 0, 0, 0, 1 );
	}

	/// <summary>The meshes of a file its import_filter takes.</summary>
	static IEnumerable<MeshFile.Mesh> Taken( MeshFile f, Kv3.Table t )
	{
		var filter = t["import_filter"] as Kv3.Table;
		var named = filter is null ? [] : Texts( filter, "exception_list" ).Select( Plain ).ToHashSet( StringComparer.OrdinalIgnoreCase );
		var others = filter?["exclude_by_default"] is not true;
		return f.Meshes.Where( m => named.Contains( Plain( f.Nodes[m.Node].Name ) ) != others );
	}

	Mesh Read( Kv3.Table t )
	{
		var m = new Mesh { Name = Text( t, "name" ) is { Length: > 0 } name ? name : $"unnamed_{meshes.Count + 1}" };
		// the bone it's fixed to: one the model or another mesh has, else its own file's
		var on = Text( t, "parent_bone" );
		var parent = on.Length == 0 ? null : FindBone( on ) ?? AddBone( on, null, Class( t ) == "RenderMeshFile" ? InFile( t, on ) : Matrix.Identity );
		var stay = parent is null ? 0 : (uint)m.BoneIndex( parent );
		var place = Placed( Vector( t, "angles" ), Vector( t, "origin" ) ) * (parent?.World ?? Matrix.Identity);
		Vertex At( Vector3 p, Vector3 n, Vector2 uv ) => new( Vector3.Transform( p, place ) * scale, Vector3.TransformNormal( n, place ), uv, stay, 255 );
		var material = Slashes( Text( t, "material_name" ) );
		var uv = new Vector2( Number( t, "max_u", 1 ), Number( t, "max_v", 1 ) );
		switch ( Class( t ) )
		{
			case "RenderMeshFile": ReadFile( t, m, parent ); return m;
			case "RenderPrimitiveBox":
				var size = Vector( t, "dimensions", new( 50 ) ) / 2;
				var inside = t["invert"] is true ? -1f : 1f;
				int[] segments = [Count( t, "segments_x", 1 ), Count( t, "segments_y", 1 ), Count( t, "segments_z", 1 )];
				// each face: its normal, the way u goes, the way v goes
				foreach ( var (n, right, down) in new[]
				{
					(Vector3.UnitX, Vector3.UnitY, -Vector3.UnitZ), (-Vector3.UnitX, -Vector3.UnitY, -Vector3.UnitZ),
					(Vector3.UnitY, -Vector3.UnitX, -Vector3.UnitZ), (-Vector3.UnitY, Vector3.UnitX, -Vector3.UnitZ),
					(Vector3.UnitZ, Vector3.UnitX, -Vector3.UnitY), (-Vector3.UnitZ, -Vector3.UnitX, -Vector3.UnitY),
				} )
				{
					int Along( Vector3 axis ) => segments[axis.X != 0 ? 0 : axis.Y != 0 ? 1 : 2];
					m.Grid( material, Along( right ), Along( down ), ( u, v ) => At( size * (n + right * (u * 2 - 1) + down * (v * 2 - 1)), n * inside, new Vector2( u, v ) * uv ) );
				}
				break;
			case "RenderPrimitivePlane":
				var (w, h) = (Number( t, "width", 100 ) / 2, Number( t, "height", 100 ) / 2);
				m.Grid( material, Count( t, "segments_y", 1 ), Count( t, "segments_x", 1 ), ( u, v ) => At( new( w * (v * 2 - 1), h * (u * 2 - 1), 0 ), Vector3.UnitZ, new Vector2( u, v ) * uv ) );
				break;
			case "RenderPrimitiveSphere":
				var radius = Number( t, "radius", Number( t, "dimensions", 64 ) / 2 );
				m.Grid( material, Count( t, "segments_u", 32 ), Count( t, "segments_v", 16 ), ( u, v ) =>
				{
					var (a, b) = (u * MathF.Tau, v * MathF.PI);
					var n = new Vector3( MathF.Cos( a ) * MathF.Sin( b ), MathF.Sin( a ) * MathF.Sin( b ), MathF.Cos( b ) );
					return At( n * radius, n, new Vector2( u - 0.5f, v ) * uv );
				} );
				break;
			default: LeftOut.Add( Class( t ) ); break;
		}
		if ( m.Vertices.Count > 0 ) Materials.Add( material );
		return m;
	}

	/// <summary>What a mesh file's own space is in the model, before the bone it's fixed to.</summary>
	static Matrix Import( MeshFile f, Kv3.Table t ) => Axes( f ) * Placed( Vector( t, "import_rotation" ), Vector( t, "import_translation" ) ) * Matrix.CreateScale( Number( t, "import_scale", 1 ) );

	/// <summary>Where a mesh's file has a bone; nowhere in particular if it hasn't.</summary>
	Matrix InFile( Kv3.Table t, string bone )
	{
		var f = File( Text( t, "filename" ) );
		return Array.Find( f.Nodes, n => n.Bone && Plain( n.Name ).Equals( bone, StringComparison.OrdinalIgnoreCase ) ) is { } node ? Rigid( node.World * Import( f, t ) ) : Matrix.Identity;
	}

	void ReadFile( Kv3.Table t, Mesh m, Bone parent )
	{
		var f = File( Text( t, "filename" ) );
		foreach ( var side in new[] { "x", "y", "z" } )
			if ( t[$"align_origin_{side}_type"] is string and not "None" ) LeftOut.Add( "aligning a mesh's origin" );
		var import = Import( f, t ) * (parent?.World ?? Matrix.Identity);

		// a node's bone in the model, its parents' first
		var made = new Dictionary<int, Bone>();
		Bone BoneOf( int node, Matrix? bound )
		{
			if ( made.TryGetValue( node, out var known ) ) return known;
			var above = f.Nodes[node].Parent;
			while ( above >= 0 && !f.Nodes[above].Bone ) above = f.Nodes[above].Parent;
			var on = above >= 0 ? BoneOf( above, null ) : null;
			return made[node] = AddBone( Plain( f.Nodes[node].Name ), on, Rigid( (bound ?? f.Nodes[node].World) * import ) );
		}

		// a bone nothing here is skinned to, but something of the model's asks for
		var wanted = attachments.Select( a => Text( a, "parent_bone" ) ).Concat( kept ).ToHashSet( StringComparer.OrdinalIgnoreCase );
		var used = Taken( f, t ).ToList();
		if ( used.Count == 0 ) LeftOut.Add( $"a mesh its {Path.GetFileName( Text( t, "filename" ) )} hasn't" );
		// every bone where its mesh was bound to it, before any is made as another's parent
		var bind = new Dictionary<int, Matrix>();
		foreach ( var g in used )
			foreach ( var c in g.Clusters )
				if ( c.Node >= 0 && Matrix.Invert( c.ToBone, out var fromBone ) ) bind.TryAdd( c.Node, fromBone * g.World );
		foreach ( var node in bind.Keys.Order() )
		{
			for ( var n = node; n >= 0; n = f.Nodes[n].Parent ) if ( f.Nodes[n].Bone && !made.ContainsKey( n ) ) chain.Push( n );
			while ( chain.TryPop( out var n ) ) BoneOf( n, bind.TryGetValue( n, out var b ) ? b : null );
		}

		for ( var n = 0; n < f.Nodes.Length; n++ ) if ( f.Nodes[n].Bone && wanted.Contains( Plain( f.Nodes[n].Name ) ) ) BoneOf( n, null );

		foreach ( var g in used )
		{
			var world = g.World * import;
			m.Painted |= g.Painted;
			var turned = world.GetDeterminant() < 0;
			Matrix.Invert( world, out var inverse );
			var normals = Matrix.Transpose( inverse );

			// moved by the one bone the model names; else by those it's skinned to, or the one it's under
			var under = parent;
			for ( var n = f.Nodes[g.Node].Parent; under is null && n >= 0; n = f.Nodes[n].Parent ) if ( f.Nodes[n].Bone ) under = BoneOf( n, null );
			var still = under is null ? 0 : (uint)m.BoneIndex( under );
			var skin = parent is null && g.Clusters.Length > 0 ? Enumerable.Range( 0, g.Points.Length ).Select( i => Skin( m, g, made, i, still ) ).ToArray() : null;
			var names = g.Materials.Select( w => MaterialFor( w.Name, w.Texture ) ).ToArray();
			if ( names.Length == 0 ) names = [MaterialFor( f.Nodes[g.Node].Name, "" )];

			Vertex At( MeshFile.Corner c )
			{
				var (b, w) = skin is null ? (still, 255u) : skin[c.Point];
				var n = Vector3.TransformNormal( c.Normal, normals );
				return new( Vector3.Transform( g.Points[c.Point], world ) * scale, n.LengthSquared() > 1e-12f ? Vector3.Normalize( n ) : Vector3.UnitZ, new( c.Uv.X, 1 - c.Uv.Y ), b, w, c.Blend, c.Tint );
			}
			foreach ( var (material, a, b, c) in g.Triangles )
			{
				var wears = names[Math.Clamp( material, 0, names.Length - 1 )];
				if ( turned ) m.Triangle( wears, At( a ), At( c ), At( b ) );
				else m.Triangle( wears, At( a ), At( b ), At( c ) );
			}
		}
	}

	readonly Stack<int> chain = new();

	/// <summary>The four bones that move a point most, their weights a byte each and 255 together.</summary>
	static (uint Bones, uint Weights) Skin( Mesh m, MeshFile.Mesh g, Dictionary<int, Bone> made, int point, uint still )
	{
		var most = g.Weights[point].Where( w => g.Clusters[w.Cluster].Node >= 0 && w.Weight > 0 ).OrderByDescending( w => w.Weight ).Take( 4 ).ToArray();
		if ( most.Length == 0 ) return (still, 255);
		var sum = most.Sum( w => w.Weight );
		var (bones, weights, left) = (0u, 0u, 255);
		for ( var i = most.Length - 1; i >= 0; i-- )
		{
			var share = i == 0 ? left : (int)MathF.Round( most[i].Weight / sum * 255 );
			left -= share;
			bones |= (uint)m.BoneIndex( made[g.Clusters[most[i].Cluster].Node] ) << 8 * i;
			weights |= (uint)share << 8 * i;
		}
		if ( most.Length > 1 ) m.Influences = 4;
		return (bones, weights);
	}

	/// <summary>Where a bone is and how it's turned, without its scale.</summary>
	static Matrix Rigid( Matrix m )
	{
		var x = Vector3.Normalize( new( m.M11, m.M12, m.M13 ) );
		var y = new Vector3( m.M21, m.M22, m.M23 );
		y = Vector3.Normalize( y - x * Vector3.Dot( x, y ) );
		var z = Vector3.Cross( x, y );
		return new( x.X, x.Y, x.Z, 0, y.X, y.Y, y.Z, 0, z.X, z.Y, z.Z, 0, m.M41, m.M42, m.M43, 1 );
	}

	// ---- written

	byte[] Write()
	{
		var file = new Resource( 1 );

		// the bones something needs, each on the nearest above it that's needed too: parents first
		// a model with nothing on a bone has no skeleton, whatever bones it's given
		if ( meshes.All( m => m.Bones.Count == 0 ) && !attachments.Any( a => FindBone( Text( a, "parent_bone" ) ) is not null ) ) bones.Clear();
		foreach ( var b in meshes.SelectMany( m => m.Bones ) ) b.Keep = true;
		foreach ( var a in attachments ) if ( FindBone( Text( a, "parent_bone" ) ) is { } on ) on.Keep = true;
		foreach ( var b in bones.Where( b => kept.Contains( b.Name ) ).ToList() ) b.Keep = true;
		foreach ( var s in shapes ) if ( FindBone( Text( s, "parent_bone" ) ) is { } on ) on.Keep = true;
		foreach ( var b in bones ) while ( b.Parent is { Keep: false } ) b.Parent = b.Parent.Parent;
		var skeleton = new List<Bone>();
		void Take( Bone b ) { if ( b is null || skeleton.Contains( b ) ) return; Take( b.Parent ); skeleton.Add( b ); }
		foreach ( var b in bones.Where( b => b.Keep ) ) Take( b );
		foreach ( var b in skeleton ) b.World.Translation *= scale;

		var embedded = new List<object>();
		for ( var i = 0; i < meshes.Count; i++ )
		{
			var m = meshes[i];
			var data = file.Add( "MDAT", Kv3.Write( MeshData( m, i ) ) );
			var buffers = file.Add( "MBUF", Buffers( m ) );
			embedded.Add( new Kv3.Table { { "name", m.Name.ToLowerInvariant() }, { "mesh_index", i }, { "data_block", data }, { "vbib_block", buffers }, { "morph_block", -1 } } );
		}
		var control = new Kv3.Table { { "embedded_meshes", embedded.ToArray() } };
		if ( new Collision( this, skeleton ).Write( shapes ) is { } physics ) control.Add( "embedded_physics", new Kv3.Table { { "phys_data_block", file.Add( "PHYS", Kv3.Write( physics ) ) } } );
		file.Add( "CTRL", Kv3.Write( control ) );

		var locals = skeleton.Select( b => { Matrix.Invert( b.Parent?.World ?? Matrix.Identity, out var from ); return b.World * from; } ).ToArray();
		var (groups, masks) = Groups();
		var levels = Levels( out var distances );
		var table = new List<object>();
		var starts = new List<object>();
		foreach ( var m in meshes ) { starts.Add( table.Count ); table.AddRange( m.Bones.Select( b => (object)skeleton.IndexOf( b ) ) ); }
		const int modelDoc = 1 << 23, skinned = 1 << 10, boneUsed = 0x7CC0; // the flags compiled bones have
		file.Add( "DATA", Kv3.Write( new Kv3.Table
		{
			{ "m_name", path }, { "m_modelInfo", new Kv3.Table { { "m_nFlags", modelDoc | (skeleton.Count > 0 ? skinned : 0) }, { "m_keyValueText", "" } } },
			{ "m_refMeshes", meshes.Select( _ => (object)null ) }, { "m_refMeshGroupMasks", masks }, { "m_refLODGroupMasks", levels },
			{ "m_lodGroupSwitchDistances", distances }, { "m_refPhysicsData", Array.Empty<object>() },
			{ "m_meshGroups", groups.Select( g => (object)g.Name ) }, { "m_nDefaultMeshGroupMask", groups.Count == 0 ? -1L : groups.Select( ( g, i ) => g.First ? 1L << i : 0 ).Sum() },
			{ "m_materialGroups", MaterialGroups() },
			{ "m_modelSkeleton", new Kv3.Table
			{
				{ "m_boneName", skeleton.Select( b => b.Name ) }, { "m_nParent", skeleton.Select( b => (object)skeleton.IndexOf( b.Parent ) ) },
				{ "m_boneSphere", skeleton.Select( b => (object)(double)Reach( b ) ) }, { "m_nFlag", skeleton.Select( _ => (object)boneUsed ) },
				{ "m_bonePosParent", locals.Select( l => List( l.Translation ) ) }, { "m_boneRotParent", locals.Select( l => List( Quaternion.CreateFromRotationMatrix( l ) ) ) },
			} },
			{ "m_remappingTable", table }, { "m_remappingTableStarts", starts },
		} ) );
		return file.ToArray();
	}

	/// <summary>How far from a bone what it moves goes.</summary>
	float Reach( Bone b )
	{
		var most = 0f;
		foreach ( var m in meshes )
		{
			var at = (uint)m.Bones.IndexOf( b );
			foreach ( var v in m.Vertices )
				for ( var i = 0; i < 4; i++ )
					if ( (v.Weights >> 8 * i & 255) != 0 && (v.Bones >> 8 * i & 255) == at && m.Bones.Count > 0 ) most = MathF.Max( most, Vector3.Distance( v.Position, b.World.Translation ) );
		}
		return most;
	}

	/// <summary>Each body group's choices, as the masks of the meshes each shows.</summary>
	(List<(string Name, bool First)>, object[]) Groups()
	{
		var groups = new List<(string, bool)>();
		var masks = new long[meshes.Count];
		foreach ( var g in bodyGroups )
		{
			var choices = Children( g ).ToList();
			for ( var c = 0; c < choices.Count; c++ )
			{
				foreach ( var shown in Texts( choices[c], "meshes" ) )
					for ( var i = 0; i < meshes.Count; i++ ) if ( meshes[i].Name.Equals( shown, StringComparison.OrdinalIgnoreCase ) ) masks[i] |= 1L << groups.Count;
				groups.Add( ($"{Text( g, "name" )}_@{c}", c == 0) );
			}
		}
		// what no group has is always shown
		if ( groups.Count == 0 ) return (groups, masks.Select( _ => (object)-1L ).ToArray());
		if ( masks.Contains( 0 ) ) groups.Add( ("autodefault", true) );
		return (groups, masks.Select( m => (object)(m == 0 ? 1L << groups.Count - 1 : m) ).ToArray());
	}

	/// <summary>Which levels of detail each mesh is drawn at. One simplified from another mesh is that mesh.</summary>
	object[] Levels( out object[] distances )
	{
		var masks = new int[meshes.Count];
		for ( var l = 0; l < Math.Min( lods.Count, 8 ); l++ )
			foreach ( var name in Texts( lods[l], "meshes" ) )
				for ( var i = 0; i < meshes.Count; i++ ) if ( meshes[i].Name.Equals( name, StringComparison.OrdinalIgnoreCase ) ) masks[i] |= 1 << l;
		if ( lods.Any( l => Number( l, "auto_simplify_mode", 0 ) != 0 ) ) LeftOut.Add( "simplified levels of detail" );
		// the same at every level: one level
		var all = (1 << Math.Min( lods.Count, 8 )) - 1;
		var one = masks.All( m => m == all || m == 0 );
		distances = one ? [] : lods.Take( 8 ).Select( l => (object)Number( l, "switch_threshold", 0 ) ).ToArray();
		return masks.Select( m => (object)(one || m == 0 ? 255 : m) ).ToArray();
	}

	object[] MaterialGroups()
	{
		var worn = meshes.SelectMany( m => m.Indices.Keys ).Distinct().ToList();
		var groups = new List<object> { new Kv3.Table { { "m_name", "default" }, { "m_materials", worn } } };
		foreach ( var g in materialGroups )
		{
			var to = (g["remaps"] as object[] ?? []).OfType<Kv3.Table>().GroupBy( r => Slashes( Text( r, "from" ) ) ).ToDictionary( r => r.Key, r => Slashes( Text( r.Last(), "to" ) ) );
			groups.Add( new Kv3.Table { { "m_name", Text( g, "name" ) }, { "m_materials", worn.Select( m => to.GetValueOrDefault( m, m ) ).ToArray() } } );
			foreach ( var m in worn ) if ( to.TryGetValue( m, out var other ) ) Materials.Add( other );
		}
		return groups.ToArray();
	}

	Kv3.Table MeshData( Mesh m, int index )
	{
		var min = m.Vertices.Aggregate( new Vector3( float.MaxValue ), ( a, v ) => Vector3.Min( a, v.Position ) );
		var max = m.Vertices.Aggregate( new Vector3( float.MinValue ), ( a, v ) => Vector3.Max( a, v.Position ) );
		var binding = new Kv3.Table { { "m_hBuffer", 0 }, { "m_nBindOffsetBytes", 0 } };
		var (draws, start) = (new List<object>(), 0);
		foreach ( var (material, indices) in m.Indices )
		{
			draws.Add( new Kv3.Table
			{
				{ "m_nPrimitiveType", "RENDER_PRIM_TRIANGLES" }, { "m_nBaseVertex", 0 }, { "m_nVertexCount", m.Vertices.Count },
				{ "m_nStartIndex", start }, { "m_nIndexCount", indices.Count }, { "m_nInstanceCount", 0 }, { "m_flUvDensity", UvDensity( m, indices ) },
				{ "m_vTintColor", new object[] { 1.0, 1.0, 1.0 } }, { "m_flAlpha", 1.0 }, { "m_material", material },
				{ "m_vertexBuffers", new object[] { binding } }, { "m_indexBuffer", binding }, { "m_CullDataIndex", -1 }, { "m_nMeshID", 0 },
			} );
			start += indices.Count;
		}
		return new Kv3.Table
		{
			{ "m_sceneObjects", new object[] { new Kv3.Table { { "m_vMinBounds", List( min ) }, { "m_vMaxBounds", List( max ) }, { "m_drawCalls", draws } } } },
			{ "m_skeleton", new Kv3.Table { { "m_bones", m.Bones.Select( b => MeshBone( m, b ) ).ToArray() }, { "m_nBoneWeightCount", m.Influences } } },
			{ "m_attachments", index == 0 ? attachments.Select( Attachment ).ToArray() : [] }, { "m_hitboxsets", Array.Empty<object>() },
		};
	}

	Kv3.Table MeshBone( Mesh m, Bone b )
	{
		Matrix.Invert( b.World, out var i );
		var parent = b.Parent;
		while ( parent is not null && !m.Bones.Contains( parent ) ) parent = parent.Parent;
		return new()
		{
			{ "m_boneName", b.Name }, { "m_parentName", parent?.Name ?? "" }, { "m_flSphereRadius", Reach( b ) },
			{ "m_invBindPose", new object[] { i.M11, i.M21, i.M31, i.M41, i.M12, i.M22, i.M32, i.M42, i.M13, i.M23, i.M33, i.M43 } },
		};
	}

	Kv3.Table Attachment( Kv3.Table a )
	{
		object[] Three( object first, object rest ) => [first, rest, rest];
		var name = Text( a, "name" );
		return new()
		{
			{ "key", name },
			{ "value", new Kv3.Table
			{
				{ "m_name", name }, { "m_influenceNames", Three( FindBone( Text( a, "parent_bone" ) )?.Name ?? "", "" ) },
				{ "m_vInfluenceOffsets", Three( List( Vector( a, "relative_origin" ) * scale ), List( default( Vector3 ) ) ) },
				{ "m_vInfluenceRotations", Three( List( Angles( Vector( a, "relative_angles" ) ) ), List( Quaternion.Identity ) ) },
				{ "m_influenceWeights", new object[] { 1.0, 0.0, 0.0 } }, { "m_bInfluenceRootTransform", new object[] { false, false, false } },
				{ "m_nInfluences", 1 }, { "m_bIgnoreRotation", a["ignore_rotation"] is true },
			} },
		};
	}

	/// <summary>How many units the texture's width covers, for choosing its mip to stream: the least along any edge.</summary>
	static double UvDensity( Mesh m, List<int> indices )
	{
		var most = 0f;
		for ( var i = 0; i < indices.Count; i++ )
		{
			var (a, b) = (m.Vertices[indices[i]], m.Vertices[indices[i % 3 == 2 ? i - 2 : i + 1]]);
			var length = Vector3.Distance( a.Position, b.Position );
			if ( length > 1e-3f ) most = MathF.Max( most, Vector2.Distance( a.Uv, b.Uv ) / length );
		}
		return most > 0 ? 1 / most : 1;
	}

	/// <summary>Each vertex's tangent (along u) and which side v is on, from the triangles it's in.</summary>
	static Vector4[] Tangents( Mesh m )
	{
		var (along, down) = (new Vector3[m.Vertices.Count], new Vector3[m.Vertices.Count]);
		foreach ( var indices in m.Indices.Values )
		{
			for ( var i = 0; i < indices.Count; i += 3 )
			{
				var (a, b, c) = (m.Vertices[indices[i]], m.Vertices[indices[i + 1]], m.Vertices[indices[i + 2]]);
				var (e, g, s, t) = (b.Position - a.Position, c.Position - a.Position, b.Uv - a.Uv, c.Uv - a.Uv);
				var area = s.X * t.Y - t.X * s.Y;
				if ( MathF.Abs( area ) < 1e-12f ) continue;
				var (u, v) = ((e * t.Y - g * s.Y) / area, (g * s.X - e * t.X) / area);
				for ( var k = 0; k < 3; k++ ) { along[indices[i + k]] += u; down[indices[i + k]] += v; }
			}
		}
		return m.Vertices.Select( ( v, i ) =>
		{
			var n = v.Normal;
			var t = along[i] - n * Vector3.Dot( n, along[i] );
			if ( t.LengthSquared() < 1e-12f ) t = Vector3.Cross( n, MathF.Abs( n.Z ) < 0.9f ? Vector3.UnitZ : Vector3.UnitX );
			t = Vector3.Normalize( t );
			return new Vector4( t, Vector3.Dot( Vector3.Cross( n, t ), down[i] ) < 0 ? -1 : 1 );
		} ).ToArray();
	}

	/// <summary>The MBUF block (VBIBBlockHeader_t, as sbox-public's VmdlWriter lays it out): offsets from where each is written.</summary>
	static byte[] Buffers( Mesh m )
	{
		var fields = new List<(string Name, uint Format, int Offset)> { ("POSITION", 6, 0), ("NORMAL", 6, 12), ("TANGENT", 2, 24), ("TEXCOORD", 16, 40) }; // DXGI's numbers
		var stride = 48;
		if ( m.Bones.Count > 0 ) { fields.Add( ("BLENDINDICES", 30, stride) ); stride += 4; }
		if ( m.Influences > 1 ) { fields.Add( ("BLENDWEIGHT", 28, stride) ); stride += 4; }
		if ( m.Painted ) { fields.Add( ("TEXCOORD4", 28, stride) ); fields.Add( ("TEXCOORD5", 28, stride + 4) ); stride += 8; } // VertexPaintBlendParams, VertexPaintTintColor
		var indices = m.Indices.Values.SelectMany( x => x ).ToList();
		const int vertexHeader = 16, indexHeader = vertexHeader + 24, fieldsAt = indexHeader + 24;
		var verticesAt = fieldsAt + fields.Count * 56;
		var indicesAt = verticesAt + m.Vertices.Count * stride;
		var file = new MemoryStream();
		var w = new BinaryWriter( file );
		void Array( int target, int count ) { w.Write( target - (int)file.Position ); w.Write( count ); }
		Array( vertexHeader, 1 );
		Array( indexHeader, 1 );
		w.Write( m.Vertices.Count );
		w.Write( stride );
		Array( fieldsAt, fields.Count );
		Array( verticesAt, m.Vertices.Count * stride );
		w.Write( indices.Count );
		w.Write( 4 );
		w.Write( 0L );
		Array( indicesAt, indices.Count * 4 );
		foreach ( var (name, format, offset) in fields )
		{
			var text = new byte[32];
			Encoding.ASCII.GetBytes( name.TrimEnd( '4', '5' ), text );
			w.Write( text );
			w.Write( name[^1] is '4' or '5' ? name[^1] - '0' : 0 );
			w.Write( format );
			w.Write( offset );
			w.Write( 0 );
			w.Write( 0 );
			w.Write( 0 );
		}
		var tangents = Tangents( m );
		for ( var i = 0; i < m.Vertices.Count; i++ )
		{
			var ((p, n, uv, bones, weights, blend, tint), t) = (m.Vertices[i], tangents[i]);
			foreach ( var f in new[] { p.X, p.Y, p.Z, n.X, n.Y, n.Z, t.X, t.Y, t.Z, t.W, uv.X, uv.Y } ) w.Write( f );
			if ( m.Bones.Count > 0 ) w.Write( bones );
			if ( m.Influences > 1 ) w.Write( weights );
			if ( m.Painted ) { w.Write( blend ); w.Write( tint ); }
		}
		foreach ( var i in indices ) w.Write( i );
		return file.ToArray();
	}

	/// <summary>What a model collides with: the shapes its PhysicsShapeList has, each on its bone.</summary>
	sealed class Collision( Models model, List<Bone> skeleton )
	{
		readonly List<string> surfaces = new(), tags = new();
		static int Index( List<string> list, string of ) { if ( !list.Contains( of ) ) list.Add( of ); return list.IndexOf( of ); }

		public Kv3.Table Write( List<Kv3.Table> shapes )
		{
			var parts = new List<(Bone On, List<object> Spheres, List<object> Capsules, List<object> Hulls)>();
			foreach ( var s in shapes )
			{
				var on = model.FindBone( Text( s, "parent_bone" ) );
				var at = parts.FindIndex( p => p.On == on );
				if ( at < 0 ) { parts.Add( (on, new(), new(), new()) ); at = parts.Count - 1; }
				Kv3.Table Shape( string name, Kv3.Table data ) => new()
				{
					{ "m_nCollisionAttributeIndex", Index( tags, Text( s, "collision_tags" ) ) }, { "m_nSurfacePropertyIndex", Index( surfaces, Text( s, "surface_prop" ) is { Length: > 0 } p ? p : "default" ) },
					{ "m_UserFriendlyName", Text( s, "name" ) }, { name, data },
				};
				void Hull( IEnumerable<Vector3> points )
				{
					var outside = Outside( points.ToList(), (int)Number( s, "maxHullVertices", 0 ) );
					if ( outside.Count < 4 ) { model.LeftOut.Add( "a hull of nothing" ); return; }
					parts[at].Hulls.Add( Shape( "m_Hull", new()
					{
						{ "m_vCentroid", List( outside.Aggregate( Vector3.Add ) / outside.Count ) }, { "m_Vertices", outside.Select( List ).ToArray() },
						{ "m_Bounds", new Kv3.Table { { "m_vMinBounds", List( outside.Aggregate( Vector3.Min ) ) }, { "m_vMaxBounds", List( outside.Aggregate( Vector3.Max ) ) } } },
					} ) );
				}
				var placed = Placed( Vector( s, "angles" ), Vector( s, "origin" ) );
				Matrix.Invert( on?.World ?? Matrix.Identity, out var toBone );
				var scale = model.scale;
				switch ( Class( s ) )
				{
					case "PhysicsShapeBox":
						var half = Vector( s, "dimensions", new( 50 ) ) / 2;
						Hull( from x in new[] { -1, 1 } from y in new[] { -1, 1 } from z in new[] { -1, 1 } select Vector3.Transform( half * new Vector3( x, y, z ), placed ) * scale );
						break;
					case "PhysicsShapeSphere":
						parts[at].Spheres.Add( Shape( "m_Sphere", new() { { "m_vCenter", List( Vector( s, "center", Vector( s, "origin" ) ) * scale ) }, { "m_flRadius", Number( s, "radius", 1 ) * scale } } ) );
						break;
					case "PhysicsShapeCapsule":
						parts[at].Capsules.Add( Shape( "m_Capsule", new() { { "m_vCenter", new object[] { List( Vector( s, "point0" ) * scale ), List( Vector( s, "point1" ) * scale ) } }, { "m_flRadius", Number( s, "radius", 1 ) * scale } } ) );
						break;
					case "PhysicsShapeCylinder":
						var (bottom, top, radius) = (Vector( s, "point0" ), Vector( s, "point1" ), Number( s, "radius", 1 ));
						var axis = Vector3.Normalize( top - bottom );
						var side = Vector3.Normalize( Vector3.Cross( axis, MathF.Abs( axis.Z ) < 0.9f ? Vector3.UnitZ : Vector3.UnitX ) );
						Hull( from end in new[] { bottom, top } from i in Enumerable.Range( 0, 16 ) select (end + Vector3.Transform( side * radius, Quaternion.CreateFromAxisAngle( axis, i * MathF.Tau / 16 ) )) * scale );
						break;
					case "PhysicsHullFromRender":
						Hull( model.meshes.SelectMany( m => m.Vertices ).Select( v => Vector3.Transform( v.Position, toBone ) ) );
						break;
					case "PhysicsHullFile":
						var f = model.File( Text( s, "filename" ) );
						var import = Axes( f ) * Placed( Vector( s, "offset_angles" ), Vector( s, "offset_origin" ) ) * Matrix.CreateScale( Number( s, "import_scale", 1 ) );
						var points = Taken( f, s ).Select( g => g.Points.Select( p => Vector3.Transform( p, g.World * import ) * scale ).ToList() ).ToList();
						if ( Text( s, "import_mode" ) == "HullPerMesh" ) points.ForEach( Hull );
						else Hull( points.SelectMany( p => p ) );
						break;
					default: model.LeftOut.Add( Class( s ) ); break;
				}
			}
			parts.RemoveAll( p => p.Spheres.Count + p.Capsules.Count + p.Hulls.Count == 0 );
			if ( parts.Count == 0 ) return null;
			var onBones = parts.Any( p => p.On is not null );
			object[] Pose( Bone b ) { var w = b?.World ?? Matrix.Identity; return [w.M11, w.M21, w.M31, w.M41, w.M12, w.M22, w.M32, w.M42, w.M13, w.M23, w.M33, w.M43]; }
			return new()
			{
				{ "m_nFlags", 0 },
				{ "m_boneNames", onBones ? parts.Select( p => p.On?.Name ?? skeleton.FirstOrDefault()?.Name ?? "" ).ToArray() : [] }, { "m_bindPose", onBones ? parts.Select( p => Pose( p.On ) ).ToArray() : [] },
				{ "m_parts", parts.Select( p => new Kv3.Table
				{
					{ "m_nFlags", 0 }, { "m_flMass", 0.0 }, { "m_flInertiaScale", 1.0 }, { "m_nCollisionAttributeIndex", 0 },
					{ "m_rnShape", new Kv3.Table { { "m_spheres", p.Spheres }, { "m_capsules", p.Capsules }, { "m_hulls", p.Hulls }, { "m_meshes", Array.Empty<object>() }, { "m_CollisionAttributeIndices", Array.Empty<object>() } } },
				} ).ToArray() },
				{ "m_surfacePropertyHashes", surfaces.Select( s => (object)(long)Token( s ) ) },
				// solid is what a shape is without any
				{ "m_collisionAttributes", tags.Select( t => new Kv3.Table { { "m_PhysicsTagStrings", t.Split( [' ', ','], StringSplitOptions.RemoveEmptyEntries ).Where( x => x != "solid" ) } } ) },
			};
		}

		/// <summary>The points farthest out each of many ways: a hull's corners, without the ones that hardly matter.</summary>
		static List<Vector3> Outside( List<Vector3> points, int most )
		{
			if ( points.Count == 0 ) return points;
			var ways = most > 0 ? Math.Max( most, 14 ) : 128;
			var found = new HashSet<Vector3>();
			for ( var i = 0; i < ways * 4 && found.Count < ways; i++ )
			{
				// the axes and the corners first, then a spiral over the sphere
				var z = 1 - 2 * (i - 13.5f) / (ways * 4 - 14);
				var a = i * 2.3999632f;
				var way = i < 14 ? new Vector3( i < 6 ? (i == 0 ? 1 : i == 1 ? -1 : 0) : (i & 1) * 2 - 1, i < 6 ? (i == 2 ? 1 : i == 3 ? -1 : 0) : (i >> 1 & 1) * 2 - 1, i < 6 ? (i == 4 ? 1 : i == 5 ? -1 : 0) : i < 10 ? 1 : -1 )
					: new Vector3( MathF.Cos( a ) * MathF.Sqrt( MathF.Max( 0, 1 - z * z ) ), MathF.Sin( a ) * MathF.Sqrt( MathF.Max( 0, 1 - z * z ) ), z );
				found.Add( points.MaxBy( p => Vector3.Dot( p, way ) ) );
			}
			return found.ToList();
		}

		/// <summary>A name's hash, as the engine's string tokens are: MurmurHash2 of it in lower case.</summary>
		static uint Token( string s )
		{
			const uint m = 0x5bd1e995;
			var b = Encoding.ASCII.GetBytes( s.ToLowerInvariant() );
			var h = 0x31415926u ^ (uint)b.Length;
			var i = 0;
			for ( ; i + 4 <= b.Length; i += 4 )
			{
				var k = BitConverter.ToUInt32( b, i ) * m;
				h = h * m ^ (k ^ k >> 24) * m;
			}
			if ( i < b.Length )
			{
				for ( var j = b.Length - 1; j >= i; j-- ) h ^= (uint)b[j] << 8 * (j - i);
				h *= m;
			}
			h = (h ^ h >> 13) * m;
			return h ^ h >> 15;
		}
	}
}
