# Legacy Windows application

The original C# and WPF client is preserved in [schema/](schema/). For the current Tauri app, see the [main README](../README.md).

## Run the original client

Use Windows and the .NET 10 SDK. Run these commands from the repository root.

```powershell
dotnet restore legacy/schema/schema.sln
dotnet build legacy/schema/schema.sln -c Release
dotnet run --project legacy/schema/schema/schema.csproj
```

The client checks GitHub for updates and signs in to MEGA anonymously. Click **Refresh** to load the collection. A failed MEGA login closes the app.

## Maintenance

The solution contains one WPF project. `MainWindow.xaml` defines the layout, `MainWindow.xaml.cs` handles navigation and downloads, and `InodeDataClass.cs` handles node storage and search. Icons, images, and publish profiles remain with the project.

Published builds read [schema/schema/ver.txt](../schema/schema/ver.txt) at its original repository path. Preserve that file for compatibility. Keep it aligned with the legacy version when publishing a C# update. Tauri releases use separate version metadata.
