// What the editor's nodes name of its windows, which aren't here.
global using static Sandbox.Internal.GlobalGameNamespace;
global using static Sandbox.Internal.GlobalToolsNamespace;

namespace Editor.Graphs
{
	static class GraphCanvas { public const float GridSpacing = 12; }
}

namespace Editor.AnimGraph
{
	static class WindowExtensions { public static void ReflectChildParametersToParent( this Window _, InternalReferencedGraphNode node ) { } }
}
