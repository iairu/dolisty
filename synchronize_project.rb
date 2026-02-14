#!/usr/bin/env ruby
require 'xcodeproj'

# This script synchronizes the Xcode project with the file system.
# It removes references to files that are no longer on disk and adds new .swift files,
# creating groups to match the directory structure.

project_path = 'TodoList.xcodeproj'
project = Xcodeproj::Project.open(project_path)
main_target = project.targets.find { |t| t.name == 'TodoList' }
raise "Target 'TodoList' not found" unless main_target

# Ensure the main group exists
todo_group = project.main_group['TodoList']
unless todo_group
  puts "Group 'TodoList' not found, creating it or finding 'animenews'..."
  todo_group = project.main_group['animenews']
  if todo_group
      todo_group.name = 'TodoList'
      todo_group.path = 'TodoList'
  else
      # Create if missing
      todo_group = project.new_group('TodoList', 'TodoList')
  end
end

# --- 1. Remove references to files that no longer exist on disk ---
# We iterate over a copy of the array because we are modifying it during iteration.
# Use main_group recursive children to catch all
project.main_group.recursive_children.to_a.each do |child|
  next unless child.is_a?(Xcodeproj::Project::Object::PBXFileReference)
  
  begin
    real_path = child.real_path
    
    unless File.exist?(real_path)
      puts "Removing missing file reference: #{child.path}"
      child.remove_from_project
      main_target.source_build_phase.remove_file_reference(child)
      main_target.resources_build_phase.remove_file_reference(child)
    end
  rescue
    # Ignore errors resolving paths for now, or remove them
    # puts "Could not resolve path for '#{child.path}'"
  end
end

# --- 2. Add new .swift files from disk ---
# Get all swift files in TodoList directory
disk_swift_files = Dir.glob('TodoList/**/*.swift').map { |f| File.expand_path(f) }

# Get all known files in the project
project_files_set = project.files.map { |f| 
    begin 
        f.real_path.to_s 
    rescue 
        nil 
    end 
}.compact.to_set

files_to_add = disk_swift_files.reject { |path| project_files_set.include?(path) }

files_to_add.each do |path|
    puts "Adding #{File.basename(path)}"
    
    # Calculate relative path from project root
    # Project root is where .xcodeproj is.
    # path is /Users/.../TodoList/TodoList/App/TodoListApp.swift
    # We want TodoList/App/TodoListApp.swift
    
    relative_path = path.sub(File.expand_path('.') + '/', '')
    
    dir_structure = File.dirname(relative_path).split('/')
    
    current_group = project.main_group
    
    dir_structure.each do |dir_name|
        # Check if we can find the group
        next_group = current_group[dir_name]
        
        # If not, create it
        if next_group.nil?
            puts "Creating group: #{dir_name} in #{current_group.path}"
            next_group = current_group.new_group(dir_name)
        end
        
        current_group = next_group
    end
    
    # Now we are in the correct group
    puts "Adding file to group: #{current_group.path}"
    file_ref = current_group.new_reference(path)
    main_target.add_file_references([file_ref])
end

# --- 3. Add WebDist Folder Reference ---
web_dist_path = File.expand_path('TodoList/Resources/WebDist')
if File.directory?(web_dist_path)
    # Ensure groups exist
    todo_group = project.main_group['TodoList']
    unless todo_group
        puts "Error: TodoList group not found"
        # Recover or exit?
        todo_group = project.main_group
    end
    
    resources_group = todo_group['Resources']
    unless resources_group
        puts "Creating Resources group..."
        resources_group = todo_group.new_group('Resources', 'Resources')
    end

    # Check if already added
    existing_ref = resources_group['WebDist']
    
    unless existing_ref
        puts "Adding WebDist folder reference..."
        
        # Add as a folder reference
        web_dist_ref = resources_group.new_reference(web_dist_path)
        
        # Add to Resources Build Phase
        main_target.resources_build_phase.add_file_reference(web_dist_ref)
    else
        puts "WebDist already exists in project."
    end
end

# --- 4. Add "Build Web App" Run Script Phase ---
puts "Checking for 'Build Web App' build phase..."
build_phase_name = "Build Web App"
existing_phase = main_target.shell_script_build_phases.find { |bp| bp.name == build_phase_name }

unless existing_phase
    puts "Adding 'Build Web App' run script phase..."
    phase = main_target.new_shell_script_build_phase(build_phase_name)
    phase.shell_path = "/bin/sh"
    phase.shell_script = "${SRCROOT}/scripts/build_web.sh"
    
    # Move to top of build phases (before Compile Sources)
    main_target.build_phases.insert(0, phase)
    main_target.build_phases.delete_at(main_target.build_phases.length - 1)
else
    puts "'Build Web App' phase already exists."
end

puts "Project synchronization complete."
project.save()
