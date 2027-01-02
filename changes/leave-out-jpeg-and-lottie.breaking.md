Breaking: JPEG images and Lottie animations each have a feature, `jpeg` and `lottie`, on by default, so an app that uses
neither can leave them out and ship less. With `default-features = false` you now name the ones your pages use:
`features = ["jpeg", "lottie"]`. In the C library they come with `api`.

<!-- upgrade: none, a diagnostic names the feature -->
