use super::*;

pub(super) fn maybe_capture_recording_frame(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
) -> Result<()> {
    if let Some(recorder) = recording {
        let fps = recorder.fps as f64;
        let frame_step_seconds = 1.0 / fps;
        if recorder.should_capture_this_tick(frame_step_seconds) {
            recorder.capture_frame(harness)?;
        }
    }
    Ok(())
}

pub(super) fn encode_video(recorder: &ActiveRecording, output_path: &Path) -> Result<()> {
    let input_pattern = recorder.frame_dir.path().join("frame_%06d.png");
    let mut cmd = base_ffmpeg_command(recorder, &input_pattern);
    add_video_codec(&mut cmd, recorder.format);
    finish_ffmpeg_command(&mut cmd, output_path)
}

fn base_ffmpeg_command(recorder: &ActiveRecording, input: &Path) -> std::process::Command {
    let mut cmd = ProcessService::create_command("ffmpeg");
    cmd.args(["-y", "-framerate"])
        .arg(recorder.fps.to_string())
        .args(["-i"])
        .arg(input)
        .arg("-an");
    cmd
}

fn add_video_codec(cmd: &mut std::process::Command, format: VideoFormat) {
    match format {
        VideoFormat::Webm => {
            cmd.arg("-c:v")
                .arg("libvpx-vp9")
                .arg("-pix_fmt")
                .arg("yuv420p")
                .arg("-b:v")
                .arg("0")
                .arg("-crf")
                .arg("32")
                .arg("-row-mt")
                .arg("1")
                .arg("-cpu-used")
                .arg("4");
        }
        VideoFormat::Mp4 => {
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-pix_fmt")
                .arg("yuv420p")
                .arg("-preset")
                .arg("veryfast")
                .arg("-crf")
                .arg("23")
                .arg("-movflags")
                .arg("+faststart");
        }
    }
}

fn finish_ffmpeg_command(cmd: &mut std::process::Command, output_path: &Path) -> Result<()> {
    cmd.arg(output_path)
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());

    let status = cmd
        .status()
        .context("failed to start ffmpeg (install ffmpeg for video recording steps)")?;
    if !status.success() {
        bail!("ffmpeg failed to encode video: {}", output_path.display());
    }
    Ok(())
}
