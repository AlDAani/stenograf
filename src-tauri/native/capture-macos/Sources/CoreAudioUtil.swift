import CoreAudio
import Foundation

let systemObject = AudioObjectID(kAudioObjectSystemObject)

func propertyAddress(_ selector: AudioObjectPropertySelector, _ scope: AudioObjectPropertyScope = kAudioObjectPropertyScopeGlobal) -> AudioObjectPropertyAddress {
  AudioObjectPropertyAddress(mSelector: selector, mScope: scope, mElement: kAudioObjectPropertyElementMain)
}

func ownProcessObject() -> AudioObjectID? {
  var address = propertyAddress(kAudioHardwarePropertyTranslatePIDToProcessObject)
  var pid = getpid()
  var object = AudioObjectID(kAudioObjectUnknown)
  var size = UInt32(MemoryLayout<AudioObjectID>.size)
  let status = AudioObjectGetPropertyData(systemObject, &address, UInt32(MemoryLayout<pid_t>.size), &pid, &size, &object)
  guard status == noErr, object != kAudioObjectUnknown else { return nil }
  return object
}

func defaultOutputDevice() -> AudioObjectID? {
  var address = propertyAddress(kAudioHardwarePropertyDefaultOutputDevice)
  var device = AudioObjectID(kAudioObjectUnknown)
  var size = UInt32(MemoryLayout<AudioObjectID>.size)
  guard AudioObjectGetPropertyData(systemObject, &address, 0, nil, &size, &device) == noErr, device != kAudioObjectUnknown else { return nil }
  return device
}

func deviceUID(_ device: AudioObjectID) -> String? {
  var address = propertyAddress(kAudioDevicePropertyDeviceUID)
  var uid: Unmanaged<CFString>?
  var size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
  guard AudioObjectGetPropertyData(device, &address, 0, nil, &size, &uid) == noErr, let uid else { return nil }
  return uid.takeRetainedValue() as String
}

func nominalSampleRate(_ device: AudioObjectID) -> Double? {
  var address = propertyAddress(kAudioDevicePropertyNominalSampleRate)
  var rate = Float64(0)
  var size = UInt32(MemoryLayout<Float64>.size)
  guard AudioObjectGetPropertyData(device, &address, 0, nil, &size, &rate) == noErr, rate > 0 else { return nil }
  return rate
}
