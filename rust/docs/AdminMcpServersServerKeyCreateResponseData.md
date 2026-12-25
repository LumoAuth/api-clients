# AdminMcpServersServerKeyCreateResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | Option<**String**> |  | [optional]
**kid** | Option<**String**> | Key id: the first 16 hexadecimal characters of SHA-256 over the public key. | [optional]
**server_key** | Option<**String**> | lmsk_…: the private key, shown once. null when you registered your own public key. | [optional]
**keys** | Option<[**Vec<serde_json::Value>**](serde_json::Value.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


