#!/usr/bin/env python3
"""Writes Apple/Dolisty.xcodeproj: the iPhone/iPad app with its widget
extension, the Apple Watch app, the Mac app and the tests, from the files under Apple/. Run it after adding or removing a
Swift file or a language, and commit the result:

    python3 Apple/Scripts/make-project.py

The project is in Xcode 14's format (objectVersion 56), so it opens in
Xcode 14.2 on macOS 12 as well as in the newest Xcode.
"""
import hashlib
import os
import re

here = os.path.dirname(os.path.abspath(__file__))
apple = os.path.dirname(here)

VERSION = '0.8.0'
BUILD = '800'
IOS_MIN = '15.0'
MAC_MIN = '12.0'
# A watch app in one target (no WatchKit extension) needs watchOS 9.
WATCH_MIN = '9.0'


def oid(*key):
    return hashlib.md5('/'.join(key).encode()).hexdigest()[:24].upper()


def files(folder, ext):
    return sorted(f for f in os.listdir(os.path.join(apple, folder)) if f.endswith(ext))


SAFE = re.compile(r'^[A-Za-z0-9_./$]+$')


def q(s):
    if isinstance(s, str) and SAFE.match(s) and not s.startswith('$('):
        return s
    s = str(s).replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n')
    return '"%s"' % s


def render(v, indent):
    pad = '\t' * indent
    if isinstance(v, dict):
        out = '{\n'
        for k, x in v.items():
            out += '%s\t%s = %s;\n' % (pad, q(k), render(x, indent + 1))
        return out + pad + '}'
    if isinstance(v, list):
        out = '(\n'
        for x in v:
            out += '%s\t%s,\n' % (pad, render(x, indent + 1))
        return out + pad + ')'
    return q(v)


objects = {}


def add(key, isa, **fields):
    i = oid(key)
    obj = {'isa': isa}
    obj.update(fields)
    objects[i] = obj
    return i


def fileref(folder, name, kind):
    return add('ref/%s/%s' % (folder, name), 'PBXFileReference', lastKnownFileType=kind, path=name, sourceTree='<group>')


def kind_of(name):
    if name.endswith('.swift'):
        return 'sourcecode.swift'
    if name.endswith('.xcassets'):
        return 'folder.assetcatalog'
    if name.endswith('.plist'):
        return 'text.plist.xml'
    if name.endswith('.entitlements'):
        return 'text.plist.entitlements'
    if name.endswith('.h'):
        return 'sourcecode.c.h'
    if name.endswith('.modulemap'):
        return 'sourcecode.module-map'
    return 'text'


def group(key, name, children, path=None):
    fields = {'children': children, 'sourceTree': '<group>'}
    if path:
        fields['path'] = path
    else:
        fields['name'] = name
    return add('group/' + key, 'PBXGroup', **fields)


# ---------------------------------------------------------------- files

refs = {}
folder_groups = []
for folder in ('Shared', 'Core', 'iOS', 'Widget', 'Watch', 'macOS', 'Tests', 'UITests'):
    names = sorted(n for n in os.listdir(os.path.join(apple, folder)) if not n.startswith('.'))
    children = []
    for n in names:
        if n == 'DolistyCoreFFI':
            sub = [fileref('Core/DolistyCoreFFI', m, kind_of(m)) for m in sorted(os.listdir(os.path.join(apple, folder, n)))]
            children.append(group('Core/DolistyCoreFFI', n, sub, path=n))
            continue
        refs[folder + '/' + n] = fileref(folder, n, kind_of(n))
        children.append(refs[folder + '/' + n])
    folder_groups.append(group(folder, folder, children, path=folder))

langs = sorted(d[:-6] for d in os.listdir(os.path.join(apple, 'Resources')) if d.endswith('.lproj'))
langs = ['en'] + [l for l in langs if l != 'en']
strings_refs = [add('strings/' + l, 'PBXFileReference', lastKnownFileType='text.plist.strings', name=l,
                    path='%s.lproj/Localizable.strings' % l, sourceTree='<group>') for l in langs]
strings = add('variant/Localizable.strings', 'PBXVariantGroup', children=strings_refs, name='Localizable.strings', sourceTree='<group>')
folder_groups.append(group('Resources', 'Resources', [strings], path='Resources'))

ios_app = add('product/ios', 'PBXFileReference', explicitFileType='wrapper.application', includeInIndex='0', path='Dolisty.app', sourceTree='BUILT_PRODUCTS_DIR')
mac_app = add('product/mac', 'PBXFileReference', explicitFileType='wrapper.application', includeInIndex='0', path='Dolisty.app', sourceTree='BUILT_PRODUCTS_DIR')
widget_appex = add('product/widget', 'PBXFileReference', explicitFileType='wrapper.app-extension', includeInIndex='0', path='DolistyWidget.appex', sourceTree='BUILT_PRODUCTS_DIR')
tests_bundle = add('product/tests', 'PBXFileReference', explicitFileType='wrapper.cfbundle', includeInIndex='0', path='DolistyTests.xctest', sourceTree='BUILT_PRODUCTS_DIR')
watch_app = add('product/watch', 'PBXFileReference', explicitFileType='wrapper.application', includeInIndex='0', path='DolistyWatch.app', sourceTree='BUILT_PRODUCTS_DIR')
uitests_bundle = add('product/uitests', 'PBXFileReference', explicitFileType='wrapper.cfbundle', includeInIndex='0', path='DolistyUITests.xctest', sourceTree='BUILT_PRODUCTS_DIR')
products = group('Products', 'Products', [ios_app, widget_appex, watch_app, mac_app, tests_bundle, uitests_bundle])
main_group = group('main', 'main', folder_groups + [products])
del objects[main_group]['name']


def build_file(target, ref):
    return add('build/%s/%s' % (target, ref), 'PBXBuildFile', fileRef=ref)


def phase(target, isa, refs_):
    return add('phase/%s/%s' % (target, isa), isa, buildActionMask='2147483647',
               files=[build_file(target, r) for r in refs_], runOnlyForDeploymentPostprocessing='0')


rust_outputs = ['$(PROJECT_DIR)/build/rust/$(PLATFORM_NAME)/libdolisty_mobile.a']


def rust_phase(target):
    return add('phase/%s/rust' % target, 'PBXShellScriptBuildPhase', alwaysOutOfDate='1', buildActionMask='2147483647',
               files=[], inputFileListPaths=[], inputPaths=[], name='Rust core', outputFileListPaths=[],
               outputPaths=rust_outputs, runOnlyForDeploymentPostprocessing='0', shellPath='/bin/bash',
               shellScript='"$PROJECT_DIR/Scripts/build-core.sh"\n', showEnvVarsInLog='0')


def swift(folder):
    return [refs['%s/%s' % (folder, n)] for n in files(folder, '.swift')]


core_swift = [refs['Core/DolistyCore.swift']]
# Built into the iPhone app as well as the widget: the feed the app writes
# for the widget, and the widget's "complete" intent.
widget_shared_swift = [refs['Widget/WidgetShared.swift']]

# ---------------------------------------------------------------- settings

project_common = {
    'ALWAYS_SEARCH_USER_PATHS': 'NO',
    'CLANG_ANALYZER_NONNULL': 'YES',
    'CLANG_CXX_LANGUAGE_STANDARD': 'gnu++20',
    'CLANG_ENABLE_MODULES': 'YES',
    'CLANG_ENABLE_OBJC_ARC': 'YES',
    'CLANG_WARN_DOCUMENTATION_COMMENTS': 'NO',
    'COPY_PHASE_STRIP': 'NO',
    'CURRENT_PROJECT_VERSION': BUILD,
    'DEAD_CODE_STRIPPING': 'YES',
    'DEVELOPMENT_LANGUAGE': 'en',
    'ENABLE_STRICT_OBJC_MSGSEND': 'YES',
    'ENABLE_USER_SCRIPT_SANDBOXING': 'NO',
    'GCC_C_LANGUAGE_STANDARD': 'gnu11',
    'GCC_NO_COMMON_BLOCKS': 'YES',
    'IPHONEOS_DEPLOYMENT_TARGET': IOS_MIN,
    'LIBRARY_SEARCH_PATHS': ['$(inherited)', '$(PROJECT_DIR)/build/rust/$(PLATFORM_NAME)'],
    'LOCALIZATION_PREFERS_STRING_CATALOGS': 'NO',
    'MACOSX_DEPLOYMENT_TARGET': MAC_MIN,
    'WATCHOS_DEPLOYMENT_TARGET': WATCH_MIN,
    'MARKETING_VERSION': VERSION,
    'MTL_FAST_MATH': 'YES',
    'SWIFT_INCLUDE_PATHS': ['$(inherited)', '$(PROJECT_DIR)/Core/DolistyCoreFFI'],
    'SWIFT_VERSION': '5.0',
}
project_debug = dict(project_common, **{
    'DEBUG_INFORMATION_FORMAT': 'dwarf',
    'ENABLE_TESTABILITY': 'YES',
    'GCC_DYNAMIC_NO_PIC': 'NO',
    'GCC_OPTIMIZATION_LEVEL': '0',
    'GCC_PREPROCESSOR_DEFINITIONS': ['DEBUG=1', '$(inherited)'],
    'MTL_ENABLE_DEBUG_INFO': 'INCLUDE_SOURCE',
    'ONLY_ACTIVE_ARCH': 'YES',
    'SWIFT_ACTIVE_COMPILATION_CONDITIONS': 'DEBUG',
    'SWIFT_OPTIMIZATION_LEVEL': '-Onone',
})
project_release = dict(project_common, **{
    'DEBUG_INFORMATION_FORMAT': 'dwarf-with-dsym',
    'ENABLE_NS_ASSERTIONS': 'NO',
    'MTL_ENABLE_DEBUG_INFO': 'NO',
    'SWIFT_COMPILATION_MODE': 'wholemodule',
    'SWIFT_OPTIMIZATION_LEVEL': '-O',
    'VALIDATE_PRODUCT': 'YES',
})

link_core = ['$(inherited)', '-ldolisty_mobile', '-framework', 'Security', '-framework', 'SystemConfiguration', '-framework', 'CoreFoundation']

ios_settings = {
    'ASSETCATALOG_COMPILER_APPICON_NAME': 'AppIcon',
    'ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME': 'AccentColor',
    'CODE_SIGN_ENTITLEMENTS': 'iOS/Dolisty.entitlements',
    'CODE_SIGN_STYLE': 'Automatic',
    'DEVELOPMENT_TEAM': '',
    'ENABLE_PREVIEWS': 'YES',
    'INFOPLIST_FILE': 'iOS/Info.plist',
    'LD_RUNPATH_SEARCH_PATHS': ['$(inherited)', '@executable_path/Frameworks'],
    'OTHER_LDFLAGS': link_core,
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.ios',
    'PRODUCT_MODULE_NAME': 'DolistyApp',
    'PRODUCT_NAME': 'Dolisty',
    'SDKROOT': 'iphoneos',
    'SUPPORTED_PLATFORMS': 'iphoneos iphonesimulator',
    'SUPPORTS_MACCATALYST': 'NO',
    'SWIFT_EMIT_LOC_STRINGS': 'NO',
    'TARGETED_DEVICE_FAMILY': '1,2',
}
# The home screen and Lock Screen widget (Widget/): no Rust core of its
# own, it reads what the app writes to the shared App Group.
widget_settings = {
    'APPLICATION_EXTENSION_API_ONLY': 'YES',
    'CODE_SIGN_ENTITLEMENTS': 'Widget/DolistyWidget.entitlements',
    'CODE_SIGN_STYLE': 'Automatic',
    'DEVELOPMENT_TEAM': '',
    'INFOPLIST_FILE': 'Widget/Info.plist',
    'LD_RUNPATH_SEARCH_PATHS': ['$(inherited)', '@executable_path/Frameworks', '@executable_path/../../Frameworks'],
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.ios.widget',
    'PRODUCT_NAME': 'DolistyWidget',
    'SDKROOT': 'iphoneos',
    'SKIP_INSTALL': 'YES',
    'SUPPORTED_PLATFORMS': 'iphoneos iphonesimulator',
    'SUPPORTS_MACCATALYST': 'NO',
    'SWIFT_ACTIVE_COMPILATION_CONDITIONS': '$(inherited) DOLISTY_WIDGET',
    'SWIFT_EMIT_LOC_STRINGS': 'NO',
    'TARGETED_DEVICE_FAMILY': '1,2',
}
# The Apple Watch app (Watch/): no Rust core either, it shows what the
# iPhone app sends it (iOS/WatchLink.swift). Not embedded in the iPhone
# app by the project, so that the iPhone app builds without the watchOS
# platform: CI (ios.yml) builds it on its own and puts it into the .ipa
# under Dolisty.app/Watch/ when it can. In Xcode, run the "Dolisty Watch"
# scheme on a watch paired with the iPhone the app is on.
watch_settings = {
    'ASSETCATALOG_COMPILER_APPICON_NAME': 'AppIcon',
    'ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME': 'AccentColor',
    'CODE_SIGN_STYLE': 'Automatic',
    'DEVELOPMENT_TEAM': '',
    'INFOPLIST_FILE': 'Watch/Info.plist',
    'LD_RUNPATH_SEARCH_PATHS': ['$(inherited)', '@executable_path/Frameworks'],
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.ios.watchkitapp',
    'PRODUCT_NAME': 'DolistyWatch',
    'SDKROOT': 'watchos',
    'SKIP_INSTALL': 'YES',
    'SUPPORTED_PLATFORMS': 'watchos watchsimulator',
    'SWIFT_EMIT_LOC_STRINGS': 'NO',
    'TARGETED_DEVICE_FAMILY': '4',
}
mac_settings = {
    'ASSETCATALOG_COMPILER_APPICON_NAME': 'AppIcon',
    'ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME': 'AccentColor',
    'CODE_SIGN_ENTITLEMENTS': 'macOS/Dolisty.entitlements',
    # "Sign to Run Locally": no Apple developer account needed.
    'CODE_SIGN_IDENTITY': '-',
    'CODE_SIGN_STYLE': 'Automatic',
    'COMBINE_HIDPI_IMAGES': 'YES',
    'DEVELOPMENT_TEAM': '',
    'ENABLE_HARDENED_RUNTIME': 'NO',
    'ENABLE_PREVIEWS': 'YES',
    'INFOPLIST_FILE': 'macOS/Info.plist',
    'LD_RUNPATH_SEARCH_PATHS': ['$(inherited)', '@executable_path/../Frameworks'],
    'OTHER_LDFLAGS': link_core,
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.mac',
    'PRODUCT_MODULE_NAME': 'DolistyApp',
    'PRODUCT_NAME': 'Dolisty',
    'SDKROOT': 'macosx',
    'SWIFT_EMIT_LOC_STRINGS': 'NO',
}
test_settings = {
    'BUNDLE_LOADER': '$(TEST_HOST)',
    'CODE_SIGN_STYLE': 'Automatic',
    'DEVELOPMENT_TEAM': '',
    'GENERATE_INFOPLIST_FILE': 'YES',
    'OTHER_LDFLAGS': '',
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.ios.tests',
    'PRODUCT_NAME': '$(TARGET_NAME)',
    'SDKROOT': 'iphoneos',
    'SUPPORTED_PLATFORMS': 'iphoneos iphonesimulator',
    'TARGETED_DEVICE_FAMILY': '1,2',
    'TEST_HOST': '$(BUILT_PRODUCTS_DIR)/Dolisty.app/$(BUNDLE_EXECUTABLE_FOLDER_PATH)/Dolisty',
}
# Taps through the iPhone app on a simulator (XCUITest).
uitest_settings = {
    'CODE_SIGN_STYLE': 'Automatic',
    'DEVELOPMENT_TEAM': '',
    'GENERATE_INFOPLIST_FILE': 'YES',
    'PRODUCT_BUNDLE_IDENTIFIER': 'app.dolisty.ios.uitests',
    'PRODUCT_NAME': '$(TARGET_NAME)',
    'SDKROOT': 'iphoneos',
    'SUPPORTED_PLATFORMS': 'iphoneos iphonesimulator',
    'TARGETED_DEVICE_FAMILY': '1,2',
    'TEST_TARGET_NAME': 'Dolisty iOS',
}


def config_list(key, debug, release):
    d = add('config/%s/Debug' % key, 'XCBuildConfiguration', buildSettings=debug, name='Debug')
    r = add('config/%s/Release' % key, 'XCBuildConfiguration', buildSettings=release, name='Release')
    return add('configlist/' + key, 'XCConfigurationList', buildConfigurations=[d, r],
               defaultConfigurationIsVisible='0', defaultConfigurationName='Release')


# ---------------------------------------------------------------- targets

def app_target(key, name, product, platform_swift, assets, settings, extra_phases=(), dependencies=()):
    phases = [
        rust_phase(key),
        phase(key, 'PBXSourcesBuildPhase', swift('Shared') + core_swift + platform_swift),
        phase(key, 'PBXFrameworksBuildPhase', []),
        phase(key, 'PBXResourcesBuildPhase', [assets, strings]),
    ] + list(extra_phases)
    return add('target/' + key, 'PBXNativeTarget', buildConfigurationList=config_list(key, settings, settings),
               buildPhases=phases, buildRules=[], dependencies=list(dependencies), name=name, productName='Dolisty',
               productReference=product, productType='com.apple.product-type.application')


project_id = oid('project')

widget_target = add('target/widget', 'PBXNativeTarget', buildConfigurationList=config_list('widget', widget_settings, widget_settings),
                    buildPhases=[phase('widget', 'PBXSourcesBuildPhase', swift('Widget')), phase('widget', 'PBXFrameworksBuildPhase', []),
                                 phase('widget', 'PBXResourcesBuildPhase', [strings])],
                    buildRules=[], dependencies=[], name='Dolisty Widget', productName='DolistyWidget',
                    productReference=widget_appex, productType='com.apple.product-type.app-extension')
widget_proxy = add('proxy/widget', 'PBXContainerItemProxy', containerPortal=project_id, proxyType='1',
                   remoteGlobalIDString=widget_target, remoteInfo='Dolisty Widget')
widget_dep = add('dependency/widget', 'PBXTargetDependency', target=widget_target, targetProxy=widget_proxy)
embed_widget = add('phase/ios/embed', 'PBXCopyFilesBuildPhase', buildActionMask='2147483647', dstPath='',
                   dstSubfolderSpec='13', files=[add('build/ios/embed/widget', 'PBXBuildFile', fileRef=widget_appex,
                                                     settings={'ATTRIBUTES': ['RemoveHeadersOnCopy']})],
                   name='Embed Foundation Extensions', runOnlyForDeploymentPostprocessing='0')

ios_target = app_target('ios', 'Dolisty iOS', ios_app, swift('iOS') + widget_shared_swift, refs['iOS/Assets.xcassets'], ios_settings,
                        extra_phases=[embed_widget], dependencies=[widget_dep])
watch_target = add('target/watch', 'PBXNativeTarget', buildConfigurationList=config_list('watch', watch_settings, watch_settings),
                   buildPhases=[phase('watch', 'PBXSourcesBuildPhase', swift('Watch')), phase('watch', 'PBXFrameworksBuildPhase', []),
                                phase('watch', 'PBXResourcesBuildPhase', [refs['Watch/Assets.xcassets'], strings])],
                   buildRules=[], dependencies=[], name='Dolisty Watch', productName='DolistyWatch',
                   productReference=watch_app, productType='com.apple.product-type.application')
mac_target = app_target('mac', 'Dolisty macOS', mac_app, swift('macOS'), refs['macOS/Assets.xcassets'], mac_settings)
proxy = add('proxy/tests', 'PBXContainerItemProxy', containerPortal=project_id, proxyType='1',
            remoteGlobalIDString=ios_target, remoteInfo='Dolisty iOS')
dep = add('dependency/tests', 'PBXTargetDependency', target=ios_target, targetProxy=proxy)
tests_target = add('target/tests', 'PBXNativeTarget', buildConfigurationList=config_list('tests', test_settings, test_settings),
                   buildPhases=[phase('tests', 'PBXSourcesBuildPhase', swift('Tests')), phase('tests', 'PBXFrameworksBuildPhase', []),
                                phase('tests', 'PBXResourcesBuildPhase', [])],
                   buildRules=[], dependencies=[dep], name='DolistyTests', productName='DolistyTests',
                   productReference=tests_bundle, productType='com.apple.product-type.bundle.unit-test')

uiproxy = add('proxy/uitests', 'PBXContainerItemProxy', containerPortal=project_id, proxyType='1',
              remoteGlobalIDString=ios_target, remoteInfo='Dolisty iOS')
uidep = add('dependency/uitests', 'PBXTargetDependency', target=ios_target, targetProxy=uiproxy)
uitests_target = add('target/uitests', 'PBXNativeTarget', buildConfigurationList=config_list('uitests', uitest_settings, uitest_settings),
                     buildPhases=[phase('uitests', 'PBXSourcesBuildPhase', swift('UITests')), phase('uitests', 'PBXFrameworksBuildPhase', []),
                                  phase('uitests', 'PBXResourcesBuildPhase', [])],
                     buildRules=[], dependencies=[uidep], name='DolistyUITests', productName='DolistyUITests',
                     productReference=uitests_bundle, productType='com.apple.product-type.bundle.ui-testing')

objects[project_id] = {
    'isa': 'PBXProject',
    'attributes': {
        'BuildIndependentTargetsInParallel': '1',
        'LastSwiftUpdateCheck': '1420',
        'LastUpgradeCheck': '1420',
        'TargetAttributes': {
            ios_target: {'CreatedOnToolsVersion': '14.2'},
            widget_target: {'CreatedOnToolsVersion': '14.2'},
            watch_target: {'CreatedOnToolsVersion': '14.2'},
            mac_target: {'CreatedOnToolsVersion': '14.2'},
            tests_target: {'CreatedOnToolsVersion': '14.2', 'TestTargetID': ios_target},
            uitests_target: {'CreatedOnToolsVersion': '14.2', 'TestTargetID': ios_target},
        },
    },
    'buildConfigurationList': config_list('project', project_debug, project_release),
    'compatibilityVersion': 'Xcode 14.0',
    'developmentRegion': 'en',
    'hasScannedForEncodings': '0',
    'knownRegions': langs + ['Base'],
    'mainGroup': main_group,
    'productRefGroup': products,
    'projectDirPath': '',
    'projectRoot': '',
    'targets': [ios_target, widget_target, watch_target, mac_target, tests_target, uitests_target],
}

# ---------------------------------------------------------------- write

order = ['PBXBuildFile', 'PBXContainerItemProxy', 'PBXCopyFilesBuildPhase', 'PBXFileReference', 'PBXFrameworksBuildPhase', 'PBXGroup',
         'PBXNativeTarget', 'PBXProject', 'PBXResourcesBuildPhase', 'PBXShellScriptBuildPhase', 'PBXSourcesBuildPhase',
         'PBXTargetDependency', 'PBXVariantGroup', 'XCBuildConfiguration', 'XCConfigurationList']
out = '// !$*UTF8*$!\n{\n\tarchiveVersion = 1;\n\tclasses = {\n\t};\n\tobjectVersion = 56;\n\tobjects = {\n'
for isa in order:
    ids = sorted(i for i, o in objects.items() if o['isa'] == isa)
    if not ids:
        continue
    out += '\n/* Begin %s section */\n' % isa
    for i in ids:
        out += '\t\t%s = %s;\n' % (i, render(objects[i], 2))
    out += '/* End %s section */\n' % isa
out += '\t};\n\trootObject = %s;\n}\n' % project_id

proj = os.path.join(apple, 'Dolisty.xcodeproj')
os.makedirs(os.path.join(proj, 'project.xcworkspace', 'xcshareddata'), exist_ok=True)
with open(os.path.join(proj, 'project.pbxproj'), 'w') as f:
    f.write(out)
with open(os.path.join(proj, 'project.xcworkspace', 'contents.xcworkspacedata'), 'w') as f:
    f.write('<?xml version="1.0" encoding="UTF-8"?>\n<Workspace\n   version = "1.0">\n   <FileRef\n      location = "self:">\n   </FileRef>\n</Workspace>\n')
with open(os.path.join(proj, 'project.xcworkspace', 'xcshareddata', 'IDEWorkspaceChecks.plist'), 'w') as f:
    f.write('<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n'
            '<plist version="1.0">\n<dict>\n\t<key>IDEDidComputeMac32BitWarning</key>\n\t<true/>\n</dict>\n</plist>\n')


def buildable(target, name, product):
    return ('<BuildableReference\n               BuildableIdentifier = "primary"\n               BlueprintIdentifier = "%s"\n'
            '               BuildableName = "%s"\n               BlueprintName = "%s"\n'
            '               ReferencedContainer = "container:Dolisty.xcodeproj">\n            </BuildableReference>') % (target, product, name)


def scheme(target, name, tests, product='Dolisty.app'):
    ref = buildable(target, name, product)
    testables = ''
    if tests:
        testable = '         <TestableReference\n            skipped = "NO">\n            %s\n         </TestableReference>\n'
        testables = '\n      <Testables>\n%s%s      </Testables>' % (
            testable % buildable(tests_target, 'DolistyTests', 'DolistyTests.xctest'),
            testable % buildable(uitests_target, 'DolistyUITests', 'DolistyUITests.xctest'))
    return '''<?xml version="1.0" encoding="UTF-8"?>
<Scheme
   LastUpgradeVersion = "1420"
   version = "1.7">
   <BuildAction
      parallelizeBuildables = "YES"
      buildImplicitDependencies = "YES">
      <BuildActionEntries>
         <BuildActionEntry
            buildForTesting = "YES"
            buildForRunning = "YES"
            buildForProfiling = "YES"
            buildForArchiving = "YES"
            buildForAnalyzing = "YES">
            %(ref)s
         </BuildActionEntry>
      </BuildActionEntries>
   </BuildAction>
   <TestAction
      buildConfiguration = "Debug"
      selectedDebuggerIdentifier = "Xcode.DebuggerFoundation.Debugger.LLDB"
      selectedLauncherIdentifier = "Xcode.DebuggerFoundation.Launcher.LLDB"
      shouldUseLaunchSchemeArgsEnv = "YES">%(testables)s
   </TestAction>
   <LaunchAction
      buildConfiguration = "Debug"
      selectedDebuggerIdentifier = "Xcode.DebuggerFoundation.Debugger.LLDB"
      selectedLauncherIdentifier = "Xcode.DebuggerFoundation.Launcher.LLDB"
      launchStyle = "0"
      useCustomWorkingDirectory = "NO"
      ignoresPersistentStateOnLaunch = "NO"
      debugDocumentVersioning = "YES"
      debugServiceExtension = "internal"
      allowLocationSimulation = "YES">
      <BuildableProductRunnable
         runnableDebuggingMode = "0">
         %(ref)s
      </BuildableProductRunnable>
   </LaunchAction>
   <ProfileAction
      buildConfiguration = "Release"
      shouldUseLaunchSchemeArgsEnv = "YES"
      savedToolIdentifier = ""
      useCustomWorkingDirectory = "NO"
      debugDocumentVersioning = "YES">
      <BuildableProductRunnable
         runnableDebuggingMode = "0">
         %(ref)s
      </BuildableProductRunnable>
   </ProfileAction>
   <AnalyzeAction
      buildConfiguration = "Debug">
   </AnalyzeAction>
   <ArchiveAction
      buildConfiguration = "Release"
      revealArchiveInOrganizer = "YES">
   </ArchiveAction>
</Scheme>
''' % {'ref': ref, 'testables': testables}


schemes = os.path.join(proj, 'xcshareddata', 'xcschemes')
os.makedirs(schemes, exist_ok=True)
with open(os.path.join(schemes, 'Dolisty iOS.xcscheme'), 'w') as f:
    f.write(scheme(ios_target, 'Dolisty iOS', True))
with open(os.path.join(schemes, 'Dolisty Watch.xcscheme'), 'w') as f:
    f.write(scheme(watch_target, 'Dolisty Watch', False, 'DolistyWatch.app'))
with open(os.path.join(schemes, 'Dolisty macOS.xcscheme'), 'w') as f:
    f.write(scheme(mac_target, 'Dolisty macOS', False))
print('Wrote Apple/Dolisty.xcodeproj (%d objects, %d languages)' % (len(objects), len(langs)))
