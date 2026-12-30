//! Ask once for the whole drop, before changing the project or converting any pixels.

use super::*;

type Then = Box<dyn FnOnce(&mut BimApp, Quality)>;

pub(crate) struct QualityBox {
    pictures: Vec<(String, ImageSizes)>,
    choice: Quality,
    then: Then,
}

pub(super) fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn pixels((w, h): (usize, usize)) -> String {
    format!("{w} × {h} px")
}

impl BimApp {
    /// Insert, Link and Reload all read the same file again when confirmed.
    pub(crate) fn image_file_quality(&mut self, path: &Path, then: impl FnOnce(&mut BimApp, Quality) + 'static) {
        match photos::placed_sizes(path) {
            Ok(sizes) => self.choose_image_quality(vec![(name(path), sizes)], then),
            Err(text) => self.status = Status { text, error: true, folders: Vec::new() },
        }
    }

    pub(crate) fn choose_image_quality(
        &mut self,
        mut pictures: Vec<(String, ImageSizes)>,
        then: impl FnOnce(&mut BimApp, Quality) + 'static,
    ) {
        pictures.retain(|(_, sizes)| sizes.reduced());
        if pictures.is_empty() {
            // If the file changes after the preview, don't silently shrink its replacement.
            then(self, Quality::Original);
        } else {
            self.image_box = Some(ImageBox::Quality(QualityBox { pictures, choice: Quality::Standard, then: Box::new(then) }));
        }
    }

    pub(super) fn image_quality_window(&mut self, ctx: &Context, mut dialog: QualityBox) {
        let (mut ok, mut cancel) = (false, false);
        let r = crate::popup::Modal::new(egui::Id::unique("image-quality"), t("Image resolution")).width(510.0).show(ctx, |ui| {
            crate::popup::body(ui, |ui| {
                ui.label(t("The project will store fewer pixels. Small text may lose detail."));
                ui.add_space(6.0);
                let different = dialog.pictures.iter().any(|(_, s)| s.high != s.standard);
                let columns = if different { 3 } else { 2 };
                ui.columns(columns, |cols| {
                    cols[0].strong(t("Original size"));
                    cols[1].radio_value(&mut dialog.choice, Quality::Standard, t("Standard quality"));
                    if different {
                        cols[2].radio_value(&mut dialog.choice, Quality::High, t("High quality"));
                    }
                });
                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    for (name, sizes) in &dialog.pictures {
                        ui.separator();
                        ui.add(egui::Label::new(egui::RichText::new(name).strong()).truncate()).on_hover_text(name);
                        ui.columns(columns, |cols| {
                            cols[0].label(pixels(sizes.original));
                            cols[1].label(pixels(sizes.standard));
                            if different {
                                cols[2].label(pixels(sizes.high));
                            }
                        });
                    }
                });
            });
            crate::popup::footer(ui, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    cancel = ui.button(t("Cancel")).clicked();
                    ok = ui.add(crate::popup::primary(t("OK"))).clicked();
                });
            });
        });
        if ok {
            (dialog.then)(self, dialog.choice);
        } else if !cancel && !r.should_close() {
            self.image_box = Some(ImageBox::Quality(dialog));
        }
    }
}
