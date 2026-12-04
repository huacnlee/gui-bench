#include "shadow.h"

#include <QPainter>
#include <QStringList>

#include <cmath>
#include <vector>

int ShadowProvider::margin(double blur)
{
    return int(std::ceil(blur * 1.5));
}

/// Blurs a buffer of `width` x `height` alpha values with a Gaussian of `sigma`, in place.
static void gaussian(std::vector<float> &alpha, int width, int height, double sigma)
{
    if (sigma <= 0)
        return;
    const int reach = int(std::ceil(sigma * 3));
    std::vector<float> kernel(2 * reach + 1);
    float sum = 0;
    for (int k = -reach; k <= reach; ++k)
        sum += kernel[k + reach] = float(std::exp(-(k * k) / (2 * sigma * sigma)));
    for (float &w : kernel)
        w /= sum;
    std::vector<float> pass(alpha.size());
    auto at = [&](const std::vector<float> &buffer, int x, int y) {
        return x < 0 || y < 0 || x >= width || y >= height ? 0.0f : buffer[y * width + x];
    };
    for (int y = 0; y < height; ++y)
        for (int x = 0; x < width; ++x) {
            float value = 0;
            for (int k = -reach; k <= reach; ++k)
                value += kernel[k + reach] * at(alpha, x + k, y);
            pass[y * width + x] = value;
        }
    for (int y = 0; y < height; ++y)
        for (int x = 0; x < width; ++x) {
            float value = 0;
            for (int k = -reach; k <= reach; ++k)
                value += kernel[k + reach] * at(pass, x, y + k);
            alpha[y * width + x] = value;
        }
}

QImage ShadowProvider::requestImage(const QString &id, QSize *size, const QSize &)
{
    const QStringList parts = id.split(QLatin1Char('/'));
    const double blur = parts.value(0).toDouble();
    const double radius = parts.value(1).toDouble();
    const double opacity = parts.value(2).toDouble() / 100.0;
    const int m = margin(blur);
    // A nine-patch: the box is just large enough that its middle row and column are flat.
    int boxWidth = 2 * (int(std::ceil(radius)) + m) + 2;
    int boxHeight = boxWidth;
    if (parts.size() >= 5) {
        boxWidth = parts[3].toInt();
        boxHeight = parts[4].toInt();
    }
    const int width = boxWidth + 2 * m;
    const int height = boxHeight + 2 * m;

    QImage shape(width, height, QImage::Format_ARGB32_Premultiplied);
    shape.fill(Qt::transparent);
    {
        QPainter painter(&shape);
        painter.setRenderHint(QPainter::Antialiasing);
        painter.setPen(Qt::NoPen);
        painter.setBrush(Qt::black);
        painter.drawRoundedRect(QRectF(m, m, boxWidth, boxHeight), radius, radius);
    }
    std::vector<float> alpha(size_t(width) * height);
    for (int y = 0; y < height; ++y)
        for (int x = 0; x < width; ++x)
            alpha[y * width + x] = qAlpha(shape.pixel(x, y)) / 255.0f;
    gaussian(alpha, width, height, blur / 2.0);

    // The spec's `SHADOW`, 0x111827.
    QImage image(width, height, QImage::Format_ARGB32_Premultiplied);
    for (int y = 0; y < height; ++y) {
        auto *line = reinterpret_cast<QRgb *>(image.scanLine(y));
        for (int x = 0; x < width; ++x) {
            const float a = alpha[y * width + x] * float(opacity);
            line[x] = qRgba(int(0x11 * a + 0.5f), int(0x18 * a + 0.5f), int(0x27 * a + 0.5f),
                            int(255 * a + 0.5f));
        }
    }
    if (size)
        *size = image.size();
    return image;
}
