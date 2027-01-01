# DeleteExternalUserIssuerResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **str** |  | [optional] 
**revoked_tokens** | **int** |  | [optional] 
**accounts_kept** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.delete_external_user_issuer_response import DeleteExternalUserIssuerResponse

# TODO update the JSON string below
json = "{}"
# create an instance of DeleteExternalUserIssuerResponse from a JSON string
delete_external_user_issuer_response_instance = DeleteExternalUserIssuerResponse.from_json(json)
# print the JSON string representation of the object
print(DeleteExternalUserIssuerResponse.to_json())

# convert the object into a dict
delete_external_user_issuer_response_dict = delete_external_user_issuer_response_instance.to_dict()
# create an instance of DeleteExternalUserIssuerResponse from a dict
delete_external_user_issuer_response_from_dict = DeleteExternalUserIssuerResponse.from_dict(delete_external_user_issuer_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


