// A mesh file (FBX, OBJ) read by ufbx (MIT), flattened into one block of bytes for MeshFile.cs: little-endian, 32-bit ints
// and floats, strings with their length first. Coordinates are the file's own: what s&box makes of them is Models.cs's.
//   cc -O2 -shared -fPIC -I<ufbx> -o libshimmesh.so mesh.c <ufbx>/ufbx.c -lm
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ufbx.h"

typedef struct { unsigned char *at; size_t len, cap; } out;

static void put( out *o, const void *p, size_t n )
{
	if ( o->len + n > o->cap )
	{
		o->cap = (o->len + n) * 2 + 4096;
		o->at = realloc( o->at, o->cap );
		if ( !o->at ) abort();
	}
	if ( n ) memcpy( o->at + o->len, p, n );
	o->len += n;
}
static void i32( out *o, int v ) { put( o, &v, 4 ); }
static void f32( out *o, double v ) { float f = (float)v; put( o, &f, 4 ); }
static void str( out *o, ufbx_string s ) { i32( o, (int)s.length ); put( o, s.data, s.length ); }
static void vec( out *o, ufbx_vec3 v ) { f32( o, v.x ); f32( o, v.y ); f32( o, v.z ); }
// row vectors, as System.Numerics has them: the three axes, then the origin
static void mat( out *o, const ufbx_matrix *m ) { for ( int c = 0; c < 4; c++ ) vec( o, m->cols[c] ); }

static void mesh( out *o, const ufbx_node *node )
{
	const ufbx_mesh *m = node->mesh;
	i32( o, (int)node->typed_id );
	mat( o, &node->geometry_to_world );

	// a node's own materials: the same mesh may wear others elsewhere
	const ufbx_material_list *worn = node->materials.count ? &node->materials : &m->materials;
	i32( o, (int)worn->count );
	for ( size_t i = 0; i < worn->count; i++ )
	{
		const ufbx_material *w = worn->data[i];
		const ufbx_texture *t = w->fbx.diffuse_color.texture;
		str( o, w->name );
		str( o, t ? t->relative_filename.length ? t->relative_filename : t->filename : ufbx_empty_string );
	}

	i32( o, (int)m->num_vertices );
	for ( size_t i = 0; i < m->num_vertices; i++ ) vec( o, m->vertices.data[i] );

	const ufbx_skin_deformer *skin = m->skin_deformers.count ? m->skin_deformers.data[0] : NULL;
	i32( o, skin ? (int)skin->clusters.count : 0 );
	if ( skin )
	{
		for ( size_t i = 0; i < skin->clusters.count; i++ )
		{
			const ufbx_skin_cluster *c = skin->clusters.data[i];
			i32( o, c->bone_node ? (int)c->bone_node->typed_id : -1 );
			mat( o, &c->geometry_to_bone );
		}
		for ( size_t i = 0; i < m->num_vertices; i++ )
		{
			ufbx_skin_vertex v = i < skin->vertices.count ? skin->vertices.data[i] : (ufbx_skin_vertex){ 0 };
			i32( o, (int)v.num_weights );
			for ( uint32_t k = 0; k < v.num_weights; k++ ) // the heaviest first
			{
				i32( o, (int)skin->weights.data[v.weight_begin + k].cluster_index );
				f32( o, skin->weights.data[v.weight_begin + k].weight );
			}
		}
	}

	// every triangle: its material, then three corners
	size_t count_at = o->len;
	i32( o, 0 );
	int count = 0;
	uint32_t *tri = malloc( sizeof( uint32_t ) * 3 * (m->max_face_triangles + 1) );
	for ( size_t f = 0; f < m->faces.count; f++ )
	{
		ufbx_face face = m->faces.data[f];
		if ( face.num_indices < 3 ) continue;
		uint32_t n = ufbx_triangulate_face( tri, 3 * m->max_face_triangles, m, face );
		for ( uint32_t t = 0; t < n; t++, count++ )
		{
			i32( o, m->face_material.count ? (int)m->face_material.data[f] : 0 );
			for ( int k = 0; k < 3; k++ )
			{
				uint32_t ix = tri[t * 3 + k];
				i32( o, (int)m->vertex_indices.data[ix] );
				vec( o, ufbx_get_vertex_vec3( &m->vertex_normal, ix ) );
				ufbx_vec2 uv = { 0 };
				if ( m->vertex_uv.exists ) uv = ufbx_get_vertex_vec2( &m->vertex_uv, ix );
				f32( o, uv.x );
				f32( o, uv.y );
			}
		}
	}
	free( tri );
	memcpy( o->at + count_at, &count, 4 );
}

/// The file's nodes and meshes; or null, and why in error. shim_mesh_free lets it go.
unsigned char *shim_mesh_read( const char *path, int *length, char *error, int error_size )
{
	ufbx_load_opts opts = { 0 };
	opts.generate_missing_normals = true;
	opts.ignore_embedded = true;
	opts.clean_skin_weights = true;
	opts.allow_empty_faces = true;
	ufbx_error e;
	ufbx_scene *s = ufbx_load_file( path, &opts, &e );
	if ( !s )
	{
		snprintf( error, error_size, "%s%s%s", e.description.data, e.info_length ? ": " : "", e.info );
		return NULL;
	}

	out o = { 0 };
	i32( &o, s->settings.axes.up );
	i32( &o, s->settings.axes.front );
	i32( &o, s->settings.axes.right );
	i32( &o, (int)s->nodes.count );
	for ( size_t i = 0; i < s->nodes.count; i++ )
	{
		const ufbx_node *n = s->nodes.data[i];
		str( &o, n->name );
		i32( &o, n->parent ? (int)n->parent->typed_id : -1 );
		i32( &o, n->bone != NULL );
		mat( &o, &n->node_to_world );
	}
	int meshes = 0;
	size_t at = o.len;
	i32( &o, 0 );
	for ( size_t i = 0; i < s->nodes.count; i++ )
	{
		if ( !s->nodes.data[i]->mesh ) continue;
		mesh( &o, s->nodes.data[i] );
		meshes++;
	}
	memcpy( o.at + at, &meshes, 4 );
	ufbx_free_scene( s );
	*length = (int)o.len;
	return o.at;
}

/// A file's bones, and where each is in every frame of one of its takes (-1, or one it hasn't: as the file stands, one
/// frame): its axes, how many a second, how many frames,
/// the bones, then a matrix a bone a frame.
unsigned char *shim_animation_read( const char *path, int take, int *length, char *error, int error_size )
{
	ufbx_load_opts opts = { 0 };
	opts.ignore_geometry = true;
	opts.ignore_embedded = true;
	ufbx_error e;
	ufbx_scene *s = ufbx_load_file( path, &opts, &e );
	if ( !s )
	{
		snprintf( error, error_size, "%s%s%s", e.description.data, e.info_length ? ": " : "", e.info );
		return NULL;
	}
	const ufbx_anim_stack *stack = take >= 0 && (size_t)take < s->anim_stacks.count ? s->anim_stacks.data[take] : NULL;
	double fps = s->settings.frames_per_second > 0 ? s->settings.frames_per_second : 30;
	int frames = stack ? (int)((stack->time_end - stack->time_begin) * fps + 0.5) + 1 : 1;
	if ( frames > 100000 ) frames = 100000;

	out o = { 0 };
	i32( &o, s->settings.axes.up );
	i32( &o, s->settings.axes.front );
	i32( &o, s->settings.axes.right );
	f32( &o, fps );
	i32( &o, frames );
	// the nearest bone above each: what's between moves it, but isn't one
	int *index = malloc( sizeof( int ) * (s->nodes.count + 1) );
	int bones = 0;
	for ( size_t i = 0; i < s->nodes.count; i++ ) index[i] = s->nodes.data[i]->bone ? bones++ : -1;
	i32( &o, bones );
	for ( size_t i = 0; i < s->nodes.count; i++ )
	{
		const ufbx_node *n = s->nodes.data[i], *p = n->parent;
		if ( index[i] < 0 ) continue;
		while ( p && !p->bone ) p = p->parent;
		str( &o, n->name );
		i32( &o, p ? index[p->typed_id] : -1 );
	}
	free( index );
	ufbx_evaluate_opts with = { 0 };
	for ( int f = 0; f < frames; f++ )
	{
		ufbx_scene *at = stack ? ufbx_evaluate_scene( s, stack->anim, stack->time_begin + f / fps, &with, &e ) : s;
		if ( !at )
		{
			snprintf( error, error_size, "frame %d: %s", f, e.description.data );
			free( o.at );
			ufbx_free_scene( s );
			return NULL;
		}
		for ( size_t i = 0; i < at->nodes.count; i++ ) if ( at->nodes.data[i]->bone ) mat( &o, &at->nodes.data[i]->node_to_world );
		if ( at != s ) ufbx_free_scene( at );
	}
	ufbx_free_scene( s );
	*length = (int)o.len;
	return o.at;
}

void shim_mesh_free( unsigned char *p ) { free( p ); }
