use crate::define_code_value_enum;

define_code_value_enum! {
    /// Crop code and value pairs; the code is the crop-recommendation model label
    /// (source: `ai/crop_rf/views.py` `crop_dict`, labels 1–22)
    pub enum Crop(i32, &'static str) {
        Rice(1, "Rice"),
        Maize(2, "Maize"),
        Jute(3, "Jute"),
        Cotton(4, "Cotton"),
        Coconut(5, "Coconut"),
        Papaya(6, "Papaya"),
        Orange(7, "Orange"),
        Apple(8, "Apple"),
        Muskmelon(9, "Muskmelon"),
        Watermelon(10, "Watermelon"),
        Grapes(11, "Grapes"),
        Mango(12, "Mango"),
        Banana(13, "Banana"),
        Pomegranate(14, "Pomegranate"),
        Lentil(15, "Lentil"),
        Blackgram(16, "Blackgram"),
        Mungbean(17, "Mungbean"),
        Mothbeans(18, "Mothbeans"),
        Pigeonpeas(19, "Pigeonpeas"),
        Kidneybeans(20, "Kidneybeans"),
        Chickpea(21, "Chickpea"),
        Coffee(22, "Coffee"),
    }
}
