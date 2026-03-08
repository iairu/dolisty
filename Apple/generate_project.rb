require 'xcodeproj'
require 'fileutils'

project_name = '2DOListy'
project_path = "#{project_name}.xcodeproj"

FileUtils.rm_rf(project_path)

project = Xcodeproj::Project.new(project_path)
project.build_configuration_list.set_setting('MACOSX_DEPLOYMENT_TARGET', '12.0')

# Create groups
app_group = project.main_group.new_group(project_name, project_name)
resources_group = app_group.new_group('Resources', 'Resources')
webdist_group = resources_group.new_group('WebDist', 'WebDist')

# Create macOS target
target_macos = project.new_target(:application, project_name, :osx)
target_macos.build_configuration_list.set_setting('PRODUCT_BUNDLE_IDENTIFIER', "com.iairu.#{project_name}")
target_macos.build_configuration_list.set_setting('SWIFT_VERSION', '5.0')
target_macos.build_configuration_list.set_setting('MACOSX_DEPLOYMENT_TARGET', '12.0')
target_macos.build_configuration_list.set_setting('SDKROOT', 'macosx')
target_macos.build_configuration_list.set_setting('GENERATE_INFOPLIST_FILE', 'YES')
target_macos.build_configuration_list.set_setting('INFOPLIST_KEY_UIApplicationSceneManifest_Generation', 'YES')
target_macos.build_configuration_list.set_setting('INFOPLIST_KEY_UILaunchScreen_Generation', 'YES')

# Add swift files
def add_swift_files(project, group, target, dir_path)
  Dir.glob("#{dir_path}/**/*.swift").each do |file|
    # compute relative path for group
    rel_path = file.sub("#{dir_path}/", '')
    file_ref = group.new_reference(rel_path)
    target.add_file_references([file_ref])
  end
end

add_swift_files(project, app_group, target_macos, project_name)

# Add Asset Catalog
assets_ref = app_group.new_reference('Assets.xcassets')
target_macos.resources_build_phase.add_file_reference(assets_ref, true)
target_macos.build_configuration_list.set_setting('ASSETCATALOG_COMPILER_APPICON_NAME', 'AppIcon')

# Script phase to build web app
web_build_phase = target_macos.new_shell_script_build_phase("Build Web App")
web_build_phase.shell_script = "cd \"${SRCROOT}/../Web\"\nnpm install\nnpm run build\nrm -rf \"${SRCROOT}/2DOListy/Resources/WebDist\"\nmkdir -p \"${SRCROOT}/2DOListy/Resources/WebDist\"\ncp -r dist/* \"${SRCROOT}/2DOListy/Resources/WebDist/\""
target_macos.build_phases.delete(web_build_phase)
target_macos.build_phases.insert(0, web_build_phase)

# Add WebDist to resources
webdist_ref = resources_group.new_reference('WebDist')
target_macos.resources_build_phase.add_file_reference(webdist_ref, true)

project.save
