#!/usr/bin/env ruby
require 'xcodeproj'

if ARGV.include?('--help')
  puts "Usage: ruby synchronize_project.rb [--dry-run]"
  exit 0
end

dry_run = ARGV.include?('--dry-run')

project_path = 'TodoList.xcodeproj'
unless File.exist?(project_path)
  puts "Error: Project file '#{project_path}' not found."
  exit 1
end

project = Xcodeproj::Project.open(project_path)
main_target = project.targets.find { |t| t.name == 'TodoList' }
raise "Target 'TodoList' not found" unless main_target

# Ensure the main group exists
todo_group = project.main_group['TodoList']
unless todo_group
    puts "Group 'TodoList' not found, searching..."
    # Attempt to find it by path if name differs
    todo_group = project.main_group.children.find { |c| c.path == 'TodoList' }
    
    if todo_group && todo_group.name != 'TodoList'
        puts "Found group with path 'TodoList' but name '#{todo_group.name}'. Renaming..."
        todo_group.name = 'TodoList' unless dry_run
    elsif !todo_group
        puts "Group 'TodoList' completely missing. Creating..."
        todo_group = project.new_group('TodoList', 'TodoList') unless dry_run
    end
end

if todo_group
    # --- 1. Remove references to files that no longer exist on disk ---
    # We iterate over a copy of the array because we are modifying it during iteration.
    # Use main_group recursive children to catch all
    project.main_group.recursive_children.to_a.each do |child|
      next unless child.is_a?(Xcodeproj::Project::Object::PBXFileReference)
      
      begin
        real_path = child.real_path
        
        unless File.exist?(real_path)
          puts "Removing missing file reference: #{child.path}"
          unless dry_run
              child.remove_from_project
              main_target.source_build_phase.remove_file_reference(child)
              main_target.resources_build_phase.remove_file_reference(child)
          end
        end
      rescue => e
        puts "Warning: Could not resolve path for '#{child.path}': #{e.message}"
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
        
        unless dry_run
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
    end

    # --- 3. Add WebDist Folder Reference ---
    web_dist_path = File.expand_path('TodoList/Resources/WebDist')
    if File.directory?(web_dist_path)
        # Ensure groups exist
        todo_group = project.main_group['TodoList']
        unless todo_group
             # Should be handled above, but safety check
            todo_group = project.main_group
        end
        
        resources_group = todo_group['Resources']
        if !resources_group && !dry_run
            puts "Creating Resources group..."
            resources_group = todo_group.new_group('Resources', 'Resources')
        end

        if resources_group
            # Check if already added
            existing_ref = resources_group['WebDist']
            
            if !existing_ref
                puts "Adding WebDist folder reference..."
                
                unless dry_run
                    # Add as a folder reference
                    web_dist_ref = resources_group.new_reference(web_dist_path)
                    
                    # Add to Resources Build Phase
                    main_target.resources_build_phase.add_file_reference(web_dist_ref)
                end
            else
                puts "WebDist already exists in project."
            end
        end
    end

    # --- 4. Add "Build Web App" Run Script Phase ---
    puts "Checking for 'Build Web App' build phase..."
    build_phase_name = "Build Web App"
    existing_phase = main_target.shell_script_build_phases.find { |bp| bp.name == build_phase_name }

    if !existing_phase
        puts "Adding 'Build Web App' run script phase..."
        unless dry_run
            phase = main_target.new_shell_script_build_phase(build_phase_name)
            phase.shell_path = "/bin/sh"
            phase.shell_script = "${SRCROOT}/scripts/build_web.sh"
            
            # Move to top of build phases (before Compile Sources)
            main_target.build_phases.insert(0, phase)
            main_target.build_phases.delete_at(main_target.build_phases.length - 1)
        end
    else
        puts "'Build Web App' phase already exists."
    end
end


if dry_run
    puts "Dry run complete. No changes saved."
else
    puts "Project synchronization complete."
    project.save()
end
