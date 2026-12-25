# AdminActionRecordsExportResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**manifest** | **object** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional] 
**manifest_jws** | **str** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional] 
**keys** | **object** | The organization&#39;s action record keys (a JWK Set). | [optional] 
**records** | [**List[AdminActionRecordsExportResponseRecordsItem]**](AdminActionRecordsExportResponseRecordsItem.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_action_records_export_response import AdminActionRecordsExportResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminActionRecordsExportResponse from a JSON string
admin_action_records_export_response_instance = AdminActionRecordsExportResponse.from_json(json)
# print the JSON string representation of the object
print(AdminActionRecordsExportResponse.to_json())

# convert the object into a dict
admin_action_records_export_response_dict = admin_action_records_export_response_instance.to_dict()
# create an instance of AdminActionRecordsExportResponse from a dict
admin_action_records_export_response_from_dict = AdminActionRecordsExportResponse.from_dict(admin_action_records_export_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


