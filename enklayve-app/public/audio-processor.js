class AudioProcessor extends AudioWorkletProcessor {
  process(inputs, outputs, parameters) {
    const input = inputs[0];
    if (input.length > 0) {
      const pcm16 = new Int16Array(input[0].length);
      for (let i = 0; i < input[0].length; i++) {
        pcm16[i] = Math.max(-1, Math.min(1, input[0][i])) * 0x7FFF;
      }
      this.port.postMessage(pcm16);
    }
    return true;
  }
}

registerProcessor('audio-processor', AudioProcessor);
