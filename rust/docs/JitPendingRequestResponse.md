# JitPendingRequestResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**request_id** | Option<**String**> |  | [optional]
**agent_id** | Option<**String**> |  | [optional]
**agent_name** | Option<**String**> |  | [optional]
**agent** | Option<[**serde_json::Value**](.md)> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**authorization_details** | Option<[**serde_json::Value**](.md)> |  | [optional]
**justification** | Option<**String**> |  | [optional]
**risk_level** | Option<**String**> |  | [optional]
**on_behalf_of** | Option<**String**> |  | [optional]
**delegation_consent_required** | Option<**bool**> |  | [optional]
**your_consent_required** | Option<**bool**> |  | [optional]
**can_decide** | Option<**bool**> | Whether an approve or deny by the caller would be accepted now. | [optional]
**reason** | Option<**String**> | Why the caller cannot decide the request; null when `can_decide` is true. | [optional]
**reason_description** | Option<**String**> |  | [optional]
**requested_ttl** | Option<**i32**> |  | [optional]
**created_at** | Option<**String**> |  | [optional]
**expires_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


