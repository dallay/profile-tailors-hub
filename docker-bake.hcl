variable "BUILD_REVISION" {
  default = ""
}

variable "PILOT_IMAGE_TAG" {
  default = "local"
}

group "default" {
  targets = ["hub", "redirect"]
}

target "source" {
  context = "."
  dockerfile = "Dockerfile"
  args = {
    BUILD_REVISION = BUILD_REVISION
  }
}

target "hub" {
  inherits = ["source"]
  target = "hub-runtime"
  tags = ["pt-hub-pilot:${PILOT_IMAGE_TAG}"]
}

target "redirect" {
  inherits = ["source"]
  target = "links-runtime"
  tags = ["pt-links-pilot:${PILOT_IMAGE_TAG}"]
}
