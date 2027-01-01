Text shadows use the result's own rows for the blur, saving a temporary mask per letter on the CPU and when filling the GPU atlas. An extremely small blur keeps the letter visible.
