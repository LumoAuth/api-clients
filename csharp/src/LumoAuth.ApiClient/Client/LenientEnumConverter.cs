using System;
using Newtonsoft.Json;
using Newtonsoft.Json.Converters;

namespace LumoAuth.ApiClient.Client
{
    /// <summary>
    /// Reads an enum value that this version of the client does not know as
    /// <c>UnknownDefaultOpenApi</c> (0) instead of failing: a newer server can send it.
    /// </summary>
    public class LenientEnumConverter : StringEnumConverter
    {
        /// <inheritdoc />
        public override object ReadJson(JsonReader reader, Type objectType, object existingValue, JsonSerializer serializer)
        {
            try
            {
                return base.ReadJson(reader, objectType, existingValue, serializer);
            }
            catch (JsonSerializationException) when (reader.TokenType == JsonToken.String)
            {
                return Enum.ToObject(Nullable.GetUnderlyingType(objectType) ?? objectType, 0);
            }
        }
    }
}
