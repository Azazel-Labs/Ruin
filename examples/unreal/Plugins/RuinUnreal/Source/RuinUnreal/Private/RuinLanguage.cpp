#include "RuinLanguage.h"

#include "Dom/JsonObject.h"
#include "Internationalization/Culture.h"
#include "Internationalization/Internationalization.h"
#include "Internationalization/Text.h"
#include "Internationalization/TextFormatter.h"
#include "Internationalization/TextLocalizationManager.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"

#include "ruin.h"

namespace
{
	/** A whole number is one to FText::Format too, for its plurals: 3 coins, and not 3.0. */
	FFormatArgumentValue Number(double Value)
	{
		constexpr double Exact = 9007199254740992.0;
		if (FMath::IsFinite(Value) && FMath::Abs(Value) <= Exact && FMath::TruncToDouble(Value) == Value)
		{
			return FFormatArgumentValue((int64)Value);
		}
		return FFormatArgumentValue(Value);
	}

	FFormatArgumentValue Plain(FString Value)
	{
		return FFormatArgumentValue(FText::FromString(MoveTemp(Value)));
	}

	FFormatArgumentValue Bool(bool bValue)
	{
		return Plain(bValue ? TEXT("true") : TEXT("false"));
	}

	FString Say(const FString& Key, const FString& Source, FFormatNamedArguments&& Values)
	{
		FText Text;
		if (!Source.IsEmpty())
		{
			Text = FText::AsLocalizable_Advanced(TEXT("Ruin"), *Key, *Source);
		}
		else if (!FText::FindTextInLiveTable_Advanced(TEXT("Ruin"), *Key, Text))
		{
			// Neither the page nor the game says it: what's missing shows.
			return Key;
		}
		return Values.IsEmpty() ? Text.ToString() : FText::Format(FTextFormat(Text), MoveTemp(Values)).ToString();
	}

	FString From(const RuinStr& Text)
	{
		return Text.ptr ? FString(FUtf8StringView(reinterpret_cast<const UTF8CHAR*>(Text.ptr), (int32)Text.len)) : FString();
	}

	FString Quoted(const FString& Text)
	{
		return TEXT("\"") + Text.Replace(TEXT("\\"), TEXT("\\\\")).Replace(TEXT("\""), TEXT("\\\"")) + TEXT("\"");
	}

	/** The page's words, with both in one text where a count picks: as `pattern` in language.rs gathers them. */
	FString Words(RuinTranslationOutput* Output)
	{
		const FString Source = From(ruin_translation_source(Output));
		const RuinStr Plural = ruin_translation_plural(Output);
		return Plural.ptr ? TEXT("{count}|plural(one=") + Quoted(Source) + TEXT(",other=") + Quoted(From(Plural)) + TEXT(")") : Source;
	}

	bool Answer(const RuinTranslation* Asked, RuinTranslationOutput* Output, void*)
	{
		FString Key = From(Asked->key);
		if (Asked->attribute.ptr) { Key += TEXT(".") + From(Asked->attribute); }
		FFormatNamedArguments Values;
		for (size_t I = 0; I < Asked->arg_count; ++I)
		{
			const RuinModelValue& Value = Asked->args[I].value;
			Values.Add(From(Asked->args[I].name), Value.kind == RUIN_VALUE_NUMBER ? Number(Value.number)
				: Value.kind == RUIN_VALUE_BOOL ? Bool(Value.boolean) : Plain(From(Value.text)));
		}
		const FString Said = Say(Key, Words(Output), MoveTemp(Values));
		const FTCHARToUTF8 Utf8(*Said, Said.Len());
		return ruin_translation_write(Output, RuinStr{Utf8.Get(), (size_t)Utf8.Length()}) == RUIN_OK;
	}

	/** The culture the game's texts are in: in the editor, the one it previews. None while the game isn't translated to it. */
	FCulturePtr Spoken()
	{
		const FTextLocalizationManager& Texts = FTextLocalizationManager::Get();
		FInternationalization& I18N = FInternationalization::Get();
		FString Wanted = I18N.GetCurrentLanguage()->GetName();
#if WITH_EDITOR
		if (GIsEditor)
		{
			// The editor's own language isn't the game's.
			if (!Texts.IsGameLocalizationPreviewEnabled()) { return nullptr; }
			Wanted = Texts.GetConfiguredGameLocalizationPreviewLanguage();
		}
#endif
		const TArray<FString> Has = Texts.GetLocalizedCultureNames(ELocalizationLoadFlags::Game);
		// "pt-BR", then "pt", as Unreal itself looks for them.
		for (const FString& Name : I18N.GetPrioritizedCultureNames(Wanted))
		{
			if (Has.Contains(Name)) { return I18N.GetCulture(Name); }
		}
		return nullptr;
	}
}

FString RuinLanguage::Message(const FString& Key, const FString& Source, const FString& Values)
{
	FFormatNamedArguments Named;
	TSharedPtr<FJsonObject> Object;
	if (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Values), Object) && Object)
	{
		for (const auto& [Name, Value] : Object->Values)
		{
			Named.Add(FString(Name), Value->Type == EJson::Number ? Number(Value->AsNumber())
				: Value->Type == EJson::Boolean ? Bool(Value->AsBool())
				: Plain(Value->IsNull() ? FString() : Value->AsString()));
		}
	}
	return Say(Key, Source, MoveTemp(Named));
}

FString RuinLanguage::Word(const FString& English)
{
	return FText::AsLocalizable_Advanced(TEXT("RuinWords"), *English, *English).ToString();
}

void RuinLanguage::Install(RuinModel* Model)
{
	ruin_model_set_translator(Model, &Answer, nullptr);
}

uint32 RuinLanguage::Revision()
{
	return FTextLocalizationManager::Get().GetTextRevision();
}

FString RuinLanguage::Language()
{
	const FCulturePtr Culture = Spoken();
	return Culture ? Culture->GetName() : FString();
}

bool RuinLanguage::ReadsRightToLeft()
{
	const FCulturePtr Culture = Spoken();
	return Culture && Culture->IsRightToLeft();
}
