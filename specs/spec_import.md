# Abstract
This specification is for a basic WBS view which includes both import and view, at later stage editing and saving will be added.
# User story 1 : Importing
As a user I want to be able to import an Excel file in .xls format. The Excel file will have one worksheet, and the columns are as follows:
1. Hierarchy code identifying place in the hierarchy, see Hierarchy Code definition 
2. Abstract, brief description
3. Description, multi line description

Use model/WorkPackage, to store the imported data

## Hierarchy Code
Follows following principles
code is s sequence of numbers, seperated by '.'
1 is the top
for any code with length n, there must be a same code with length n-1, and the first number one less

The hierarchy code must be added to model.rs as a Vector

# User story 2: Viewing
As a user I will view the imported workpackages in the hierarchical way. Starting the workpackage with Hierarchy Code 1, then goign down like a normal tree. Each workpackage shown in a box with the Hierarchy Code and Abstract. The boxes are connected with connector lines. 

