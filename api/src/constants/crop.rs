use crate::define_code_value_enum;

define_code_value_enum! {
    /// Crop code and value pairs; the code is the crop-recommendation model label
    /// (source: `ai/crop_rf/views.py` `crop_dict`, labels 1–22)
    pub enum Crop(i32, &'static str) {
        RICE(1, "Rice"),
        MAIZE(2, "Maize"),
        JUTE(3, "Jute"),
        COTTON(4, "Cotton"),
        COCONUT(5, "Coconut"),
        PAPAYA(6, "Papaya"),
        ORANGE(7, "Orange"),
        APPLE(8, "Apple"),
        MUSKMELON(9, "Muskmelon"),
        WATERMELON(10, "Watermelon"),
        GRAPES(11, "Grapes"),
        MANGO(12, "Mango"),
        BANANA(13, "Banana"),
        POMEGRANATE(14, "Pomegranate"),
        LENTIL(15, "Lentil"),
        BLACKGRAM(16, "Blackgram"),
        MUNGBEAN(17, "Mungbean"),
        MOTHBEANS(18, "Mothbeans"),
        PIGEONPEAS(19, "Pigeonpeas"),
        KIDNEYBEANS(20, "Kidneybeans"),
        CHICKPEA(21, "Chickpea"),
        COFFEE(22, "Coffee"),
    }
}
