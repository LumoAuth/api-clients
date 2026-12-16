# CrossAppAccessPolicy

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int32** |  | 
**ClientId** | **string** | client_id of the requesting client in this organization. | 
**TargetAudience** | **string** | Issuer URL of the target authorization server. | 
**TargetClientId** | **NullableString** | The client ID that this client has at the target; the client_id of the assertions. | 
**AllowedScopes** | **[]string** | The most that an assertion may carry; [] &#x3D; no scopes. | 
**Active** | **bool** |  | 
**CreatedAt** | **time.Time** |  | 

## Methods

### NewCrossAppAccessPolicy

`func NewCrossAppAccessPolicy(id int32, clientId string, targetAudience string, targetClientId NullableString, allowedScopes []string, active bool, createdAt time.Time, ) *CrossAppAccessPolicy`

NewCrossAppAccessPolicy instantiates a new CrossAppAccessPolicy object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCrossAppAccessPolicyWithDefaults

`func NewCrossAppAccessPolicyWithDefaults() *CrossAppAccessPolicy`

NewCrossAppAccessPolicyWithDefaults instantiates a new CrossAppAccessPolicy object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *CrossAppAccessPolicy) GetId() int32`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *CrossAppAccessPolicy) GetIdOk() (*int32, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *CrossAppAccessPolicy) SetId(v int32)`

SetId sets Id field to given value.


### GetClientId

`func (o *CrossAppAccessPolicy) GetClientId() string`

GetClientId returns the ClientId field if non-nil, zero value otherwise.

### GetClientIdOk

`func (o *CrossAppAccessPolicy) GetClientIdOk() (*string, bool)`

GetClientIdOk returns a tuple with the ClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClientId

`func (o *CrossAppAccessPolicy) SetClientId(v string)`

SetClientId sets ClientId field to given value.


### GetTargetAudience

`func (o *CrossAppAccessPolicy) GetTargetAudience() string`

GetTargetAudience returns the TargetAudience field if non-nil, zero value otherwise.

### GetTargetAudienceOk

`func (o *CrossAppAccessPolicy) GetTargetAudienceOk() (*string, bool)`

GetTargetAudienceOk returns a tuple with the TargetAudience field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTargetAudience

`func (o *CrossAppAccessPolicy) SetTargetAudience(v string)`

SetTargetAudience sets TargetAudience field to given value.


### GetTargetClientId

`func (o *CrossAppAccessPolicy) GetTargetClientId() string`

GetTargetClientId returns the TargetClientId field if non-nil, zero value otherwise.

### GetTargetClientIdOk

`func (o *CrossAppAccessPolicy) GetTargetClientIdOk() (*string, bool)`

GetTargetClientIdOk returns a tuple with the TargetClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTargetClientId

`func (o *CrossAppAccessPolicy) SetTargetClientId(v string)`

SetTargetClientId sets TargetClientId field to given value.


### SetTargetClientIdNil

`func (o *CrossAppAccessPolicy) SetTargetClientIdNil(b bool)`

 SetTargetClientIdNil sets the value for TargetClientId to be an explicit nil

### UnsetTargetClientId
`func (o *CrossAppAccessPolicy) UnsetTargetClientId()`

UnsetTargetClientId ensures that no value is present for TargetClientId, not even an explicit nil
### GetAllowedScopes

`func (o *CrossAppAccessPolicy) GetAllowedScopes() []string`

GetAllowedScopes returns the AllowedScopes field if non-nil, zero value otherwise.

### GetAllowedScopesOk

`func (o *CrossAppAccessPolicy) GetAllowedScopesOk() (*[]string, bool)`

GetAllowedScopesOk returns a tuple with the AllowedScopes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedScopes

`func (o *CrossAppAccessPolicy) SetAllowedScopes(v []string)`

SetAllowedScopes sets AllowedScopes field to given value.


### GetActive

`func (o *CrossAppAccessPolicy) GetActive() bool`

GetActive returns the Active field if non-nil, zero value otherwise.

### GetActiveOk

`func (o *CrossAppAccessPolicy) GetActiveOk() (*bool, bool)`

GetActiveOk returns a tuple with the Active field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActive

`func (o *CrossAppAccessPolicy) SetActive(v bool)`

SetActive sets Active field to given value.


### GetCreatedAt

`func (o *CrossAppAccessPolicy) GetCreatedAt() time.Time`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *CrossAppAccessPolicy) GetCreatedAtOk() (*time.Time, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *CrossAppAccessPolicy) SetCreatedAt(v time.Time)`

SetCreatedAt sets CreatedAt field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


