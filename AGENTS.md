# Repository Guidelines

## Project Structure

`schema/schema.sln` contains one WPF application in `schema/schema/`. Start with `App.xaml` for application startup and `MainWindow.xaml` for the window layout. Its code-behind, `MainWindow.xaml.cs`, handles version checks, MEGA access, navigation, and downloads. Look in `InodeDataClass.cs` for node storage and search logic.

PNG resources and ICO files sit alongside `schema.csproj`. Publish profiles live in `Properties/PublishProfiles/`. The startup version check reads `ver.txt` from GitHub. Keep release version changes separate from routine fixes.

## Build and Run

Use Windows with the .NET 10 SDK. Run these commands from the repository root.

- `dotnet restore schema/schema.sln` downloads MegaApiClient and Newtonsoft.Json.
- `dotnet build schema/schema.sln -c Release` compiles the solution in Release mode.
- `dotnet run --project schema/schema/schema.csproj` builds and launches the app in Debug mode.

Startup checks GitHub for updates and signs in to MEGA anonymously. A failed MEGA login closes the app.

## Coding Style

Use four spaces for C# indentation, place braces on separate lines, and retain the block-scoped `schema` namespace. Use PascalCase for types and methods and camelCase for locals. Keep nullable reference annotations enabled. Follow existing XAML control names such as `BTN_refresh` and `LB_status`. Update matching code-behind references when renaming controls.

## Testing

There is no automated test project or coverage threshold. Run the app and check the affected workflow manually.

1. Click Refresh and confirm the folder list loads.
2. Open a nested folder, then verify Back and Home navigation.
3. Search for a known file, try a query with no matches, and clear the search. Verify the list returns.
4. Download a small file using both the default and a custom destination. Confirm each file appears in the expected folder.

## Commits and Pull Requests

Recent commits use short, plain-language summaries with mixed capitalization. Prefer a focused imperative subject such as `Fix search after folder navigation`. Keep build output and local publish settings out of commits.

Describe the change, link any related issue, and list the manual checks performed. Include a screenshot for visible UI changes.
