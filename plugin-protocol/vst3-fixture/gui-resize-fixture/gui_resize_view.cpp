// GUI resize fixture native view implementation (X11 child window).
//
// Starts at the stock fixture's 320x240, then requests 640x480
// during attach. The resize only takes effect when the host calls
// onSize() (see the header comment), so getSize() reports 320x240
// until the host completes the handshake -- hosts that drop or
// forget a pre-attach resizeView() leave the size stuck at
// 320x240, which the Hirari GUI test detects via the mailbox
// preferred/requested fields.
#include "gui_resize_view.h"

#include <cstdint>
#include <cstring>

namespace Steinberg {
namespace Vst {

static const ViewRect kInitialRect {0, 0, 320, 240};
static const ViewRect kRequestedRect {0, 0, 640, 480};

GuiResizeView::GuiResizeView ()
: CPluginView (&kInitialRect)
{
}

GuiResizeView::~GuiResizeView ()
{
	destroyWindow ();
}

tresult PLUGIN_API GuiResizeView::isPlatformTypeSupported (FIDString type)
{
	return (type && std::strcmp (type, kPlatformTypeX11EmbedWindowID) == 0) ? kResultTrue
	                                                                           : kResultFalse;
}

tresult PLUGIN_API GuiResizeView::canResize ()
{
	return kResultTrue;
}

tresult PLUGIN_API GuiResizeView::checkSizeConstraint (ViewRect* rect)
{
	// Accept any positive size; the attach-time request below is
	// the only resize this fixture ever asks for.
	return (rect && rect->getWidth () > 0 && rect->getHeight () > 0) ? kResultTrue
	                                                                  : kResultFalse;
}

tresult PLUGIN_API GuiResizeView::onSize (ViewRect* newSize)
{
	if (!newSize || newSize->getWidth () <= 0 || newSize->getHeight () <= 0)
		return kInvalidArgument;
	// Records the new rect in CPluginView, so getSize() reflects
	// the accepted size from here on.
	const tresult result = CPluginView::onSize (newSize);
	if (m_display && m_window)
	{
		XResizeWindow (m_display, m_window,
		               static_cast<unsigned int> (newSize->getWidth ()),
		               static_cast<unsigned int> (newSize->getHeight ()));
		drawContents ();
		XFlush (m_display);
	}
	return result;
}

void GuiResizeView::attachedToParent ()
{
	if (m_display)
		return;
	m_display = XOpenDisplay (nullptr);
	if (!m_display)
		return;
	const auto parent = static_cast<::Window>(reinterpret_cast<uintptr_t> (systemWindow));
	m_window = XCreateSimpleWindow (m_display, parent, 10, 10, 320, 240, 0, 0, 0);
	if (!m_window)
	{
		XCloseDisplay (m_display);
		m_display = nullptr;
		return;
	}
	XStoreName (m_display, m_window, "HirariGuiResizeFixture");
	XMapWindow (m_display, m_window);
	XFlush (m_display);
	drawContents ();
	XSync (m_display, False);
	// Attach-time resize request. plugFrame is installed by the
	// host before attached() (when the host supports the resize
	// handshake at all); without one there is nobody to ask and
	// the view simply stays at its initial 320x240. The window
	// already exists and is mapped, so a host that answers with
	// onSize() synchronously inside resizeView() works too.
	if (plugFrame)
	{
		ViewRect requested = kRequestedRect;
		static_cast<void> (plugFrame->resizeView (this, &requested));
	}
}

void GuiResizeView::removedFromParent ()
{
	destroyWindow ();
}

void GuiResizeView::destroyWindow ()
{
	if (m_display)
	{
		if (m_window)
			XDestroyWindow (m_display, m_window);
		XCloseDisplay (m_display);
	}
	m_display = nullptr;
	m_window = 0;
}

void GuiResizeView::drawContents ()
{
	if (!m_display || !m_window)
		return;
	// Bright fill + label so attach (and the later resize) is
	// visible in screenshots even when the host window itself
	// presents black (headless Xvfb). Sized from the current
	// rect so onSize() redraws cover the resized window.
	const int32 width = getRect ().getWidth ();
	const int32 height = getRect ().getHeight ();
	if (width <= 0 || height <= 0)
		return;
	XGCValues gcValues {};
	gcValues.foreground = 0xC0288B;
	GC gc = XCreateGC (m_display, m_window, GCForeground, &gcValues);
	XFillRectangle (m_display, m_window, gc, 0, 0, width, height);
	XSetForeground (m_display, gc, 0xFFFFFF);
	XFontStruct* font = XLoadQueryFont (m_display, "fixed");
	if (font)
		XSetFont (m_display, gc, font->fid);
	const char* label = "GUI RESIZE FIXTURE";
	XDrawString (m_display, m_window, gc, 16, 32, label, static_cast<int> (std::strlen (label)));
	if (font)
		XFreeFont (m_display, font);
	XFreeGC (m_display, gc);
}

} // namespace Vst
} // namespace Steinberg
