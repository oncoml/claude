// Side-effect import: registers WebGL volume rendering backend
import '@kitware/vtk.js/Rendering/Profiles/Volume';

import vtkGenericRenderWindow from '@kitware/vtk.js/Rendering/Misc/GenericRenderWindow';
import vtkVolume from '@kitware/vtk.js/Rendering/Core/Volume';
import vtkVolumeMapper from '@kitware/vtk.js/Rendering/Core/VolumeMapper';
import vtkImageData from '@kitware/vtk.js/Common/DataModel/ImageData';
import vtkColorTransferFunction from '@kitware/vtk.js/Rendering/Core/ColorTransferFunction';
import vtkPiecewiseFunction from '@kitware/vtk.js/Common/DataModel/PiecewiseFunction';
import vtkColorMaps from '@kitware/vtk.js/Rendering/Core/ColorTransferFunction/ColorMaps';
import vtkDataArray from '@kitware/vtk.js/Common/Core/DataArray';
import vtkInteractorStyleTrackballCamera from '@kitware/vtk.js/Interaction/Style/InteractorStyleTrackballCamera';

import type { BlendMode } from '$lib/types';

const BLEND_MODE_MAP: Record<BlendMode, number> = {
  composite: 0,   // COMPOSITE_BLEND
  maximum: 1,     // MAXIMUM_INTENSITY_BLEND
  minimum: 2,     // MINIMUM_INTENSITY_BLEND
  average: 3,     // AVERAGE_INTENSITY_BLEND
};

export class VtkPipeline {
  private grw: ReturnType<typeof vtkGenericRenderWindow.newInstance> | null = null;
  private volume: ReturnType<typeof vtkVolume.newInstance> | null = null;
  private mapper: ReturnType<typeof vtkVolumeMapper.newInstance> | null = null;
  private ctfun: ReturnType<typeof vtkColorTransferFunction.newInstance> | null = null;
  private ofun: ReturnType<typeof vtkPiecewiseFunction.newInstance> | null = null;
  private imageData: ReturnType<typeof vtkImageData.newInstance> | null = null;

  initialize(container: HTMLElement) {
    this.grw = vtkGenericRenderWindow.newInstance({
      background: [0.1, 0.1, 0.15, 1.0],
    });
    this.grw.setContainer(container);
    this.grw.resize();

    const renderer = this.grw.getRenderer();
    const renderWindow = this.grw.getRenderWindow();
    const interactor = this.grw.getInteractor();

    // Use trackball camera for rotate/zoom/pan
    const style = vtkInteractorStyleTrackballCamera.newInstance();
    interactor.setInteractorStyle(style);

    // Create mapper
    this.mapper = vtkVolumeMapper.newInstance();
    this.mapper.setSampleDistance(1.0);

    // Create transfer functions
    this.ctfun = vtkColorTransferFunction.newInstance();
    this.ofun = vtkPiecewiseFunction.newInstance();

    // Create volume actor
    this.volume = vtkVolume.newInstance();
    this.volume.setMapper(this.mapper);

    const property = this.volume.getProperty();
    property.setRGBTransferFunction(0, this.ctfun);
    property.setScalarOpacity(0, this.ofun);
    property.setInterpolationTypeToLinear();
    property.setShade(false);
    property.setAmbient(0.2);
    property.setDiffuse(0.7);
    property.setSpecular(0.3);
    property.setSpecularPower(8.0);

    renderer.addVolume(this.volume);

    // Apply default color map and opacity
    this.applyColorPreset('Cool to Warm');
    this.applyOpacity(0.5, 1.0, 1.0);

    renderWindow.render();
  }

  setVolumeData(
    rgbaData: Uint8Array,
    width: number,
    height: number,
    depth: number,
  ) {
    if (!this.grw || !this.mapper) return;

    // Convert RGBA to single-component grayscale
    const numVoxels = width * height * depth;
    const grayscale = new Uint8Array(numVoxels);
    for (let i = 0; i < numVoxels; i++) {
      const offset = i * 4;
      // Luminance: 0.299R + 0.587G + 0.114B
      grayscale[i] = Math.round(
        rgbaData[offset] * 0.299 +
        rgbaData[offset + 1] * 0.587 +
        rgbaData[offset + 2] * 0.114
      );
    }

    this.imageData = vtkImageData.newInstance();
    this.imageData.setDimensions([width, height, depth]);
    this.imageData.setSpacing([1.0, 1.0, 1.0]);
    this.imageData.setOrigin([0, 0, 0]);

    const dataArray = vtkDataArray.newInstance({
      numberOfComponents: 1,
      values: grayscale,
      name: 'Scalars',
    });
    this.imageData.getPointData().setScalars(dataArray);

    this.mapper.setInputData(this.imageData);

    // Reset camera to fit the volume
    const renderer = this.grw.getRenderer();
    renderer.resetCamera();
    this.grw.getRenderWindow().render();
  }

  applyColorPreset(presetName: string) {
    if (!this.ctfun) return;
    const preset = vtkColorMaps.getPresetByName(presetName);
    if (!preset) return;
    this.ctfun.applyColorMap(preset);
    this.ctfun.setMappingRange(0, 255);
    this.ctfun.updateRange();
    this.render();
  }

  applyOpacity(
    windowCenter: number,
    windowWidth: number,
    sampleOpacity: number,
  ) {
    if (!this.ofun) return;
    this.ofun.removeAllPoints();

    // Window/level to scalar range mapping
    const low = Math.max(0, Math.round((windowCenter - windowWidth / 2) * 255));
    const high = Math.min(255, Math.round((windowCenter + windowWidth / 2) * 255));
    const mid = Math.round((low + high) / 2);

    this.ofun.addPoint(0, low > 0 ? 0.0 : sampleOpacity * 0.01);
    if (low > 1) this.ofun.addPoint(low, 0.0);
    if (mid > low && mid < high) this.ofun.addPoint(mid, sampleOpacity * 0.5);
    if (high < 254) this.ofun.addPoint(high, sampleOpacity);
    this.ofun.addPoint(255, sampleOpacity);

    this.render();
  }

  setBlendMode(mode: BlendMode) {
    if (!this.mapper) return;
    this.mapper.setBlendMode(BLEND_MODE_MAP[mode]);
    this.render();
  }

  setShading(enabled: boolean) {
    if (!this.volume) return;
    this.volume.getProperty().setShade(enabled);
    this.render();
  }

  render() {
    if (!this.grw) return;
    this.grw.getRenderWindow().render();
  }

  resize() {
    if (!this.grw) return;
    this.grw.resize();
  }

  destroy() {
    if (this.grw) {
      this.grw.delete();
      this.grw = null;
    }
    this.volume = null;
    this.mapper = null;
    this.ctfun = null;
    this.ofun = null;
    this.imageData = null;
  }
}
