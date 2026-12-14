# Componentize UI components on request
When using a UI widget the software engineer should not be bothered with styling: styling is done on a central place
Therefore, styling and other boilerplate code should be centralized. When a new iced widget is added, it should be placed, including styling in module ui/widgets. Follow port/adapter model