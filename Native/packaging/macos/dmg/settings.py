# The Dolisty disk image's layout, for dmgbuild (see Native/packaging/macos/build-app.sh).
# dmgbuild writes the Finder window's layout itself, without driving Finder,
# so it works the same on a Mac and on a CI machine.
import os.path

app = defines['app']  # noqa: F821 (dmgbuild passes it with -D)
here = defines['art']  # noqa: F821

format = 'UDZO'
filesystem = 'HFS+'
files = [app]
symlinks = {'Applications': '/Applications'}
icon = os.path.join(here, 'VolumeIcon.icns')
# background@2x.png next to it is used on Retina screens.
background = os.path.join(here, 'background.png')
window_rect = ((200, 140), (660, 400))
default_view = 'icon-view'
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False
icon_size = 112
text_size = 13
icon_locations = {
    os.path.basename(app): (170, 230),
    'Applications': (490, 230),
}
hide_extensions = [os.path.basename(app)]
