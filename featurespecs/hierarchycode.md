# Specification hierarchycode
A hierarchycode is a list of integers used in workpackages to determine the position of the workpackage in the work breakdown structure: the say a node has hierarchycode 1.b.c, then the parent is the node with hierarchycode 1.b and so forth. 

When presenting the hierarchycode the elements are printed in order, seperated by a "."(dot)

So the first child element of the top element would be presented as 1.1, its first child as 1.1.1

When importing a hierarchycode check at the end that the tree is complete: each node should have a parent, except one node, which has the shortest hierarchycode, so this node may have a code 1.2, and then its first child has code 1.2.1