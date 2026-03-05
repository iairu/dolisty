#!/usr/bin/env ruby
require 'xcodeproj'

project_path = 'TodoList.xcodeproj'
unless File.exist?(project_path)
  puts "Error: Project file '#{project_path}' not found."
  exit 1
end

project = Xcodeproj::Project.open(project_path)
test_target_name = 'TodoListTests'

# 1. Add Target if missing
main_target = project.targets.find { |t| t.name == 'TodoList' }
test_target = project.targets.find { |t| t.name == test_target_name }

unless test_target
  puts "Creating test target..."
  
  # Create the group for test files
  tests_group = project.main_group.find_subpath(test_target_name, true)
  tests_group.set_source_tree('<group>')
  tests_group.set_path(test_target_name)

  # Create unit test target
  test_target = project.new_target(:unit_test_bundle, test_target_name, :osx)
  
  # Link against main target
  test_target.add_dependency(main_target)
  
  # Configure build settings (standalone test bundle)
  test_target.build_configurations.each do |config|
    config.build_settings.delete('TEST_HOST')
    config.build_settings.delete('BUNDLE_LOADER')
    config.build_settings['SWIFT_VERSION'] = '5.0'
    config.build_settings['INFOPLIST_FILE'] = 'TodoListTests/Info.plist'
    config.build_settings['PRODUCT_BUNDLE_IDENTIFIER'] = 'com.example.TodoListTests'
    config.build_settings['PRODUCT_MODULE_NAME'] = 'TodoListTests'
    config.build_settings['LD_RUNPATH_SEARCH_PATHS'] = '$(inherited) @executable_path/../Frameworks @loader_path/../Frameworks'
  end
end

# 2. Add Test Files and App Sources to Test Target
tests_group = project.main_group.find_subpath(test_target_name, false)
unless tests_group
  tests_group = project.main_group.new_group(test_target_name, test_target_name)
end

# Add test files
disk_test_files = Dir.glob("TodoListTests/**/*.{swift,plist}").map { |f| File.expand_path(f) }
project_test_files_set = test_target.source_build_phase.files.map { |f| f.file_ref.real_path.to_s rescue nil }.compact.to_set

disk_test_files.each do |path|
  unless project_test_files_set.include?(path) || path.end_with?("Info.plist")
    puts "Adding test file: #{File.basename(path)}"
    file_ref = tests_group.new_reference(path)
    test_target.source_build_phase.add_file_reference(file_ref)
  end
end

# Add app sources to test target (except App entry point)
app_sources = Dir.glob("TodoList/**/*.{swift,xcdatamodeld}").map { |f| File.expand_path(f) }
app_sources.each do |path|
  next if path.end_with?("TodoListApp.swift") # Avoid @main conflict
  
  unless project_test_files_set.include?(path)
    file_ref = project.files.find { |f| f.real_path.to_s == path rescue false }
    if file_ref
      test_target.source_build_phase.add_file_reference(file_ref)
    end
  end
end

# Ensure test target has a resources build phase
resources_phase = test_target.resources_build_phase || test_target.new_resources_build_phase

# Add Core Data model to test target resources (.xcdatamodeld are XCVersionGroups)
model_groups = project.objects.select { |o| o.isa == 'XCVersionGroup' && o.path =~ /\.xcdatamodeld$/ }
model_groups.each do |group|
  unless resources_phase.files.any? { |f| f.file_ref == group }
    resources_phase.add_file_reference(group)
  end
end

# 3. Add test target to default TodoList scheme
scheme_path = Xcodeproj::XCScheme.shared_data_dir(project_path) + '/TodoList.xcscheme'
if File.exist?(scheme_path)
  scheme = Xcodeproj::XCScheme.new(scheme_path)
  test_action = scheme.test_action || Xcodeproj::XCScheme::TestAction.new(scheme.build_action)
  
  # Check if test target is already in the scheme
  testable_refs = test_action.testables.map { |t| t.buildable_references.first.target_name }
  unless testable_refs.include?(test_target_name)
    testable = Xcodeproj::XCScheme::TestAction::TestableReference.new(test_target)
    test_action.add_testable(testable)
    scheme.test_action = test_action
    scheme.save_as(project_path, 'TodoList')
    puts "Added test target to 'TodoList' scheme."
  end
end

project.save
puts "Successfully configured test target."
