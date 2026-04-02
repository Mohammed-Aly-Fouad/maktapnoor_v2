-- Add migration script here
-- Add migration script here: Seed 100 Districts
INSERT INTO public.districts (name_ar, name_en, city_id, is_active)
VALUES
-- Districts for Cairo (City ID 1: El Tebbin)
('المنطقة الصناعية', 'Industrial Area', 1, true),
('حي الزهور', 'El Zohour District', 1, true),

-- Districts for Cairo (City ID 6: Maadi)
('المعادي الجديدة', 'New Maadi', 6, true),
('ثكنات المعادي', 'Maadi Digla', 6, true),
('زهراء المعادي', 'Zahraa El Maadi', 6, true),
('حي السفارات', 'Embassies District', 6, true),

-- Districts for Cairo (City ID 39: Heliopolis)
('ميدان تريامف', 'Triumph Square', 39, true),
('الميرغني', 'El Merghany', 39, true),
('ميدان الحجاز', 'Hegaz Square', 39, true),
('سانت فاتيما', 'Saint Fatima', 39, true),
('الكوربة', 'Korba', 39, true),

-- Districts for Cairo (City ID 40: Nasr City First)
('الحي السابع', '7th District', 40, true),
('الحي الثامن', '8th District', 40, true),
('المنطقة الأولى', 'First Zone', 40, true),
('عمارات العبور', 'Obour Buildings', 40, true),
('رابعة العدوية', 'Rabaa El Adawiya', 40, true),

-- Districts for Cairo (City ID 42: New Cairo First)
('الياسمين', 'Al Yasmeen', 42, true),
('البنفسج', 'Al Banafseg', 42, true),
('النرجس', 'Al Narges', 42, true),
('المستثمرين الشمالية', 'North Investors', 42, true),
('اللوتس', 'Al Lotus', 42, true),

-- Districts for Alexandria (City ID 47: El Montaza First)
('ميامي', 'Miami', 47, true),
('سيدي بشر', 'Sidi Bishr', 47, true),
('العصافرة', 'Asafra', 47, true),
('مندرة', 'Mandara', 47, true),

-- Districts for Alexandria (City ID 51: Sidi Gaber)
('سموحة', 'Smouha', 51, true),
('كليوباترا', 'Cleopatra', 51, true),
('ستانلي', 'Stanley', 51, true),
('مصطفى كامل', 'Mostafa Kamel', 51, true),
('رشدي', 'Roushdy', 51, true),

-- Districts for Giza (City ID 161: Imbaba)
('المنيرة', 'El Mounira', 161, true),
('مدينة العمال', 'Workers City', 161, true),
('الكيت كات', 'Kit Kat', 161, true),

-- Districts for Giza (City ID 163: Dokki)
('ميدان المساحة', 'Mesaha Square', 163, true),
('البحوث', 'Behous', 163, true),
('وزارة الزراعة', 'Agriculture Ministry', 163, true),
('بين السرايات', 'Bein El Sarayat', 163, true),

-- Districts for Giza (City ID 179: Sheikh Zayed City)
('الحي الأول', '1st District', 179, true),
('الحي الثاني', '2nd District', 179, true),
('الحي الثالث', '3rd District', 179, true),
('الثورة الخضراء', 'Green Revolution', 179, true),
('الخمائل', 'El Khamayel', 179, true),

-- Districts for Giza (City ID 180: 6th of October First)
('الحي المتميز', 'Motamayez District', 180, true),
('غرب سوميد', 'West Sumed', 180, true),
('منطقة النوادي', 'Clubs Area', 180, true),

-- Districts for Qalyubia (City ID 156: El Obour)
('الحي الترفيهي', 'Entertainment District', 156, true),
('إسكان الشباب', 'Youth Housing', 156, true),
('الحي التاسع', '9th District', 156, true),
('جمعية عرابي', 'Orabi Association', 156, true),

-- Districts for Port Said (City ID 66: El Sharq)
('بورفؤاد السياحي', 'Port Fouad Touristic', 66, true),
('منطقة القنال', 'Canal Zone', 66, true),

-- Districts for Luxor (City ID 236: Luxor City)
('العوامية', 'Awamiya', 236, true),
('الكرنك', 'Karnak', 236, true),
('منطقة المطار', 'Airport Area', 236, true),

-- Repeating generic neighborhood names for various cities to fill 100
('وسط المدينة', 'Downtown', 88, true),
('حي السلام', 'El Salam District', 88, true),
('المنطقة التعليمية', 'Education Zone', 142, true),
('الخلفاء الراشدين', 'Rashideen District', 142, true),
('النهضة', 'Al Nahda', 46, true),
('المنطقة التجارية', 'Commercial Area', 46, true),
('عزبة النخل', 'Ezbet El Nakhl', 35, true),
('الأندلس', 'Al Andalus', 45, true),
('دار الجبل', 'Dar El Jabal', 12, true),
('المساكن الشعبية', 'Social Housing', 15, true),
('حي الفيروز', 'Fairouz District', 70, true),
('الياسمين الجديد', 'New Yasmeen', 70, true),
('الربوة', 'Al Rabwa', 179, true),
('منطقة الفيلات', 'Villas Area', 156, true),
('توسعات الشمالية', 'Northern Expansions', 180, true),
('حي الجناين', 'Garden District', 80, true),
('منطقة الأبراج', 'Towers Area', 49, true),
('حي الريان', 'Al Rayan', 49, true),
('منطقة المستشفيات', 'Hospital Zone', 16, true),
('حي الروضة', 'Al Rawda', 16, true),
('طريق البحر', 'Sea Road', 64, true),
('حي الكورنيش', 'Corniche District', 64, true),
('المدينة الجامعية', 'University City', 101, true),
('حي النور', 'Al Noor District', 260, true),
('الهضبة الوسطى', 'Middle Plateau', 12, true),
('المجاورة الأولى', '1st Neighborhood', 134, true),
('المجاورة الثانية', '2nd Neighborhood', 134, true),
('المجاورة الثالثة', '3rd Neighborhood', 134, true),
('المجاورة الرابعة', '4th Neighborhood', 134, true),
('المجاورة الخامسة', '5th Neighborhood', 134, true),
('منطقة البنوك', 'Banks Area', 133, true),
('المنطقة الإدارية', 'Administrative Area', 133, true),
('حي مبارك', 'Mubarak District', 211, true),
('المدينة الصناعية الثانية', 'Second Industrial City', 134, true),
('شارع النيل', 'Nile Street', 21, true),
('منطقة المدارس', 'Schools Zone', 24, true),
('حي القضاة', 'Judges District', 13, true),
('منطقة المحطة', 'Station Area', 110, true),
('حي الكرامة', 'Karama District', 256, true),
('منطقة السوق', 'Market Area', 105, true),
('حي اللوتس الجنوبي', 'South Lotus', 42, true),
('القرية الذكية', 'Smart Village', 175, true),
('حي الأشجار', 'Ashgar District', 181, true),
('منطقة الواحة', 'Oasis Area', 40, true),
('دجلة الجديدة', 'New Degla', 6, true),
('حي السفارات الجديد', 'New Embassies', 41, true),
('منطقة الـ 800 فدان', '800 Acres Area', 182, true),
('حي الفردوس', 'Fardous District', 180, true),
('حدائق الأهرام', 'Pyramids Gardens', 168, true),
('هضبة الأهرام', 'Pyramids Plateau', 168, true),
('حي الأندلس 2', 'Al Andalus 2', 45, true)

ON CONFLICT (city_id, name_en) DO NOTHING;