# EnableClientResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **str** |  | [optional] 
**data** | [**OAuthClient**](OAuthClient.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.enable_client_response import EnableClientResponse

# TODO update the JSON string below
json = "{}"
# create an instance of EnableClientResponse from a JSON string
enable_client_response_instance = EnableClientResponse.from_json(json)
# print the JSON string representation of the object
print(EnableClientResponse.to_json())

# convert the object into a dict
enable_client_response_dict = enable_client_response_instance.to_dict()
# create an instance of EnableClientResponse from a dict
enable_client_response_from_dict = EnableClientResponse.from_dict(enable_client_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


