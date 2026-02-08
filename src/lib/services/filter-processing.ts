/**
 * Pure pixel-processing functions for image filters.
 * Each function takes ImageData and returns a new ImageData.
 */

// Ruifrok-Johnston H&E stain vectors
const H_VECTOR = [0.644, 0.717, 0.267];
const E_VECTOR = [0.093, 0.954, 0.283];

// Precompute the inverse stain matrix for H&E deconvolution
// Matrix M = [H; E; residual], then M_inv = inverse(M)
function computeInverseStainMatrix(): number[][] {
  // Third vector (residual) is cross product of H and E, normalized
  const r = [
    H_VECTOR[1] * E_VECTOR[2] - H_VECTOR[2] * E_VECTOR[1],
    H_VECTOR[2] * E_VECTOR[0] - H_VECTOR[0] * E_VECTOR[2],
    H_VECTOR[0] * E_VECTOR[1] - H_VECTOR[1] * E_VECTOR[0],
  ];
  const rLen = Math.sqrt(r[0] * r[0] + r[1] * r[1] + r[2] * r[2]);
  r[0] /= rLen;
  r[1] /= rLen;
  r[2] /= rLen;

  // Build 3x3 matrix and invert
  const m = [H_VECTOR, E_VECTOR, r];
  return invert3x3(m);
}

function invert3x3(m: number[][]): number[][] {
  const [a, b, c] = m;
  const det =
    a[0] * (b[1] * c[2] - b[2] * c[1]) -
    a[1] * (b[0] * c[2] - b[2] * c[0]) +
    a[2] * (b[0] * c[1] - b[1] * c[0]);

  const invDet = 1 / det;
  return [
    [
      (b[1] * c[2] - b[2] * c[1]) * invDet,
      (a[2] * c[1] - a[1] * c[2]) * invDet,
      (a[1] * b[2] - a[2] * b[1]) * invDet,
    ],
    [
      (b[2] * c[0] - b[0] * c[2]) * invDet,
      (a[0] * c[2] - a[2] * c[0]) * invDet,
      (a[2] * b[0] - a[0] * b[2]) * invDet,
    ],
    [
      (b[0] * c[1] - b[1] * c[0]) * invDet,
      (a[1] * c[0] - a[0] * c[1]) * invDet,
      (a[0] * b[1] - a[1] * b[0]) * invDet,
    ],
  ];
}

const STAIN_INV = computeInverseStainMatrix();

function deconvolveStain(data: Uint8ClampedArray, channel: 0 | 1): void {
  // channel 0 = hematoxylin, 1 = eosin
  const stainVector = channel === 0 ? H_VECTOR : E_VECTOR;

  for (let i = 0; i < data.length; i += 4) {
    // Convert RGB to optical density: OD = -log10(I/255)
    const r = Math.max(data[i], 1) / 255;
    const g = Math.max(data[i + 1], 1) / 255;
    const b = Math.max(data[i + 2], 1) / 255;

    const odR = -Math.log(r) / Math.LN10;
    const odG = -Math.log(g) / Math.LN10;
    const odB = -Math.log(b) / Math.LN10;

    // Project onto stain vectors using inverse matrix
    const stainAmount =
      STAIN_INV[channel][0] * odR +
      STAIN_INV[channel][1] * odG +
      STAIN_INV[channel][2] * odB;

    // Reconstruct single-stain image
    const od = Math.max(stainAmount, 0);
    data[i] = Math.round(255 * Math.pow(10, -od * stainVector[0]));
    data[i + 1] = Math.round(255 * Math.pow(10, -od * stainVector[1]));
    data[i + 2] = Math.round(255 * Math.pow(10, -od * stainVector[2]));
    // alpha unchanged
  }
}

export function applyHematoxylin(imageData: ImageData): ImageData {
  const result = new ImageData(
    new Uint8ClampedArray(imageData.data),
    imageData.width,
    imageData.height
  );
  deconvolveStain(result.data, 0);
  return result;
}

export function applyEosin(imageData: ImageData): ImageData {
  const result = new ImageData(
    new Uint8ClampedArray(imageData.data),
    imageData.width,
    imageData.height
  );
  deconvolveStain(result.data, 1);
  return result;
}

export function applyCLAHE(
  imageData: ImageData,
  clipLimit: number = 2,
  tileSize: number = 8
): ImageData {
  const { width, height, data } = imageData;
  const result = new Uint8ClampedArray(data);

  // Convert to luminance array
  const lum = new Uint8Array(width * height);
  for (let i = 0; i < lum.length; i++) {
    const idx = i * 4;
    lum[i] = Math.round(0.299 * data[idx] + 0.587 * data[idx + 1] + 0.114 * data[idx + 2]);
  }

  // Compute tile grid dimensions
  const tilesX = Math.ceil(width / tileSize);
  const tilesY = Math.ceil(height / tileSize);

  // Compute clipped histogram and CDF for each tile
  const tileCDFs: Float32Array[] = new Array(tilesX * tilesY);

  for (let ty = 0; ty < tilesY; ty++) {
    for (let tx = 0; tx < tilesX; tx++) {
      const x0 = tx * tileSize;
      const y0 = ty * tileSize;
      const x1 = Math.min(x0 + tileSize, width);
      const y1 = Math.min(y0 + tileSize, height);
      const tilePixels = (x1 - x0) * (y1 - y0);

      // Build histogram
      const hist = new Float32Array(256);
      for (let y = y0; y < y1; y++) {
        for (let x = x0; x < x1; x++) {
          hist[lum[y * width + x]]++;
        }
      }

      // Clip histogram
      const clipCount = clipLimit * tilePixels / 256;
      let excess = 0;
      for (let i = 0; i < 256; i++) {
        if (hist[i] > clipCount) {
          excess += hist[i] - clipCount;
          hist[i] = clipCount;
        }
      }
      const redistrib = excess / 256;
      for (let i = 0; i < 256; i++) {
        hist[i] += redistrib;
      }

      // Compute CDF
      const cdf = new Float32Array(256);
      cdf[0] = hist[0];
      for (let i = 1; i < 256; i++) {
        cdf[i] = cdf[i - 1] + hist[i];
      }
      // Normalize CDF to [0, 255]
      const cdfMin = cdf[0];
      const cdfRange = cdf[255] - cdfMin;
      if (cdfRange > 0) {
        for (let i = 0; i < 256; i++) {
          cdf[i] = ((cdf[i] - cdfMin) / cdfRange) * 255;
        }
      }

      tileCDFs[ty * tilesX + tx] = cdf;
    }
  }

  // Map each pixel using bilinear interpolation of neighboring tile CDFs
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const px = x / tileSize - 0.5;
      const py = y / tileSize - 0.5;

      const tx0 = Math.max(0, Math.floor(px));
      const ty0 = Math.max(0, Math.floor(py));
      const tx1 = Math.min(tilesX - 1, tx0 + 1);
      const ty1 = Math.min(tilesY - 1, ty0 + 1);

      const fx = px - tx0;
      const fy = py - ty0;

      const val = lum[y * width + x];

      // Bilinear interpolation of 4 neighboring tile CDFs
      const v00 = tileCDFs[ty0 * tilesX + tx0][val];
      const v10 = tileCDFs[ty0 * tilesX + tx1][val];
      const v01 = tileCDFs[ty1 * tilesX + tx0][val];
      const v11 = tileCDFs[ty1 * tilesX + tx1][val];

      const newVal = Math.round(
        v00 * (1 - fx) * (1 - fy) +
        v10 * fx * (1 - fy) +
        v01 * (1 - fx) * fy +
        v11 * fx * fy
      );

      // Scale original RGB by luminance ratio
      const idx = (y * width + x) * 4;
      const origLum = lum[y * width + x] || 1;
      const scale = newVal / origLum;
      result[idx] = Math.min(255, Math.round(data[idx] * scale));
      result[idx + 1] = Math.min(255, Math.round(data[idx + 1] * scale));
      result[idx + 2] = Math.min(255, Math.round(data[idx + 2] * scale));
      // alpha unchanged
    }
  }

  return new ImageData(result, width, height);
}

export function applySobel(imageData: ImageData): ImageData {
  const { width, height, data } = imageData;
  const result = new Uint8ClampedArray(data.length);

  // Convert to luminance
  const lum = new Float32Array(width * height);
  for (let i = 0; i < lum.length; i++) {
    const idx = i * 4;
    lum[i] = 0.299 * data[idx] + 0.587 * data[idx + 1] + 0.114 * data[idx + 2];
  }

  for (let y = 1; y < height - 1; y++) {
    for (let x = 1; x < width - 1; x++) {
      // Sobel Gx kernel
      const gx =
        -lum[(y - 1) * width + (x - 1)] + lum[(y - 1) * width + (x + 1)] +
        -2 * lum[y * width + (x - 1)] + 2 * lum[y * width + (x + 1)] +
        -lum[(y + 1) * width + (x - 1)] + lum[(y + 1) * width + (x + 1)];

      // Sobel Gy kernel
      const gy =
        -lum[(y - 1) * width + (x - 1)] - 2 * lum[(y - 1) * width + x] - lum[(y - 1) * width + (x + 1)] +
        lum[(y + 1) * width + (x - 1)] + 2 * lum[(y + 1) * width + x] + lum[(y + 1) * width + (x + 1)];

      const mag = Math.min(255, Math.sqrt(gx * gx + gy * gy));
      const idx = (y * width + x) * 4;
      result[idx] = mag;
      result[idx + 1] = mag;
      result[idx + 2] = mag;
      result[idx + 3] = 255;
    }
  }

  // Set border pixels to black with full alpha
  for (let x = 0; x < width; x++) {
    result[x * 4 + 3] = 255;
    result[((height - 1) * width + x) * 4 + 3] = 255;
  }
  for (let y = 0; y < height; y++) {
    result[(y * width) * 4 + 3] = 255;
    result[(y * width + width - 1) * 4 + 3] = 255;
  }

  return new ImageData(result, width, height);
}

export function applyThreshold(imageData: ImageData, level: number = 128): ImageData {
  const { width, height, data } = imageData;
  const result = new Uint8ClampedArray(data.length);

  for (let i = 0; i < data.length; i += 4) {
    const lum = 0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2];
    const val = lum > level ? 255 : 0;
    result[i] = val;
    result[i + 1] = val;
    result[i + 2] = val;
    result[i + 3] = data[i + 3];
  }

  return new ImageData(result, width, height);
}

export function applyRemoveBackground(imageData: ImageData, cutoff: number = 220): ImageData {
  const { width, height, data } = imageData;
  const result = new Uint8ClampedArray(data);

  for (let i = 0; i < data.length; i += 4) {
    const lum = 0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2];
    if (lum > cutoff) {
      result[i] = 0;
      result[i + 1] = 0;
      result[i + 2] = 0;
    }
  }

  return new ImageData(result, width, height);
}

export function applyChannelIsolation(
  imageData: ImageData,
  channel: 'red' | 'green' | 'blue'
): ImageData {
  const { width, height, data } = imageData;
  const result = new Uint8ClampedArray(data.length);

  for (let i = 0; i < data.length; i += 4) {
    result[i] = channel === 'red' ? data[i] : 0;
    result[i + 1] = channel === 'green' ? data[i + 1] : 0;
    result[i + 2] = channel === 'blue' ? data[i + 2] : 0;
    result[i + 3] = data[i + 3];
  }

  return new ImageData(result, width, height);
}
