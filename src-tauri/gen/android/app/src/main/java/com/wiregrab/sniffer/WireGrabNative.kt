package com.wiregrab.sniffer

object WireGrabNative {
  init {
    System.loadLibrary("wiregrab_lib")
  }

  external fun onNetworkEvent(jsonPayload: String)
}
