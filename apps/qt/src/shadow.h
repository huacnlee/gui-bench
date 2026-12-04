// The drop shadows of the spec, as images. Qt Quick has no box shadow before Qt 6.9
// (`RectangularShadow`); `MultiEffect` renders its source into an offscreen texture, which the
// orders card (52 px per row, up to 3,000 rows) outgrows. So the shadow is drawn by hand: this
// provider paints a blurred rounded rectangle once, and `Shadow.qml` stretches it as a
// `BorderImage` under the card. Ids:
//
// - `blur/radius/alpha`: a nine-patch whose corners and edges fit any box of that radius;
// - `blur/radius/alpha/width/height`: the shadow of one box of exactly that size.
//
// `alpha` is in percent, the color is the spec's `SHADOW`.

#pragma once

#include <QQuickImageProvider>

class ShadowProvider : public QQuickImageProvider
{
public:
    ShadowProvider() : QQuickImageProvider(QQuickImageProvider::Image) {}

    QImage requestImage(const QString &id, QSize *size, const QSize &requestedSize) override;

    /// The margin the blur adds around the box: three standard deviations, where the CSS blur
    /// radius is two.
    static int margin(double blur);
};
