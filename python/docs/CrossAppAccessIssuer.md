# CrossAppAccessIssuer

An external identity provider whose identity assertions the organization accepts.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | 
**issuer** | **str** |  | 
**jwks_uri** | **str** | null &#x3D; found through the issuer&#39;s metadata. | 
**allowed_client_id** | **str** | Only assertions that name this client_id are accepted. | 
**allowed_redeeming_client_ids** | **List[str]** | The clients that may redeem; [] &#x3D; every client with redemption on. | 
**subject_mapping_strategy** | **str** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] 
**enabled** | **bool** |  | 
**created_at** | **datetime** |  | 

## Example

```python
from lumoauth_api_client.models.cross_app_access_issuer import CrossAppAccessIssuer

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessIssuer from a JSON string
cross_app_access_issuer_instance = CrossAppAccessIssuer.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessIssuer.to_json())

# convert the object into a dict
cross_app_access_issuer_dict = cross_app_access_issuer_instance.to_dict()
# create an instance of CrossAppAccessIssuer from a dict
cross_app_access_issuer_from_dict = CrossAppAccessIssuer.from_dict(cross_app_access_issuer_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


