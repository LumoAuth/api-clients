# CrossAppAccessClient

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int32** |  | 
**ClientId** | **string** |  | 
**Name** | **string** |  | 
**CrossAppAccessEnabled** | **bool** | The client may obtain identity assertions (it also needs a grant policy). | 
**IdJagRedemptionEnabled** | **bool** | The client may redeem identity assertions of trusted issuers. | 

## Methods

### NewCrossAppAccessClient

`func NewCrossAppAccessClient(id int32, clientId string, name string, crossAppAccessEnabled bool, idJagRedemptionEnabled bool, ) *CrossAppAccessClient`

NewCrossAppAccessClient instantiates a new CrossAppAccessClient object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCrossAppAccessClientWithDefaults

`func NewCrossAppAccessClientWithDefaults() *CrossAppAccessClient`

NewCrossAppAccessClientWithDefaults instantiates a new CrossAppAccessClient object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *CrossAppAccessClient) GetId() int32`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *CrossAppAccessClient) GetIdOk() (*int32, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *CrossAppAccessClient) SetId(v int32)`

SetId sets Id field to given value.


### GetClientId

`func (o *CrossAppAccessClient) GetClientId() string`

GetClientId returns the ClientId field if non-nil, zero value otherwise.

### GetClientIdOk

`func (o *CrossAppAccessClient) GetClientIdOk() (*string, bool)`

GetClientIdOk returns a tuple with the ClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClientId

`func (o *CrossAppAccessClient) SetClientId(v string)`

SetClientId sets ClientId field to given value.


### GetName

`func (o *CrossAppAccessClient) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *CrossAppAccessClient) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *CrossAppAccessClient) SetName(v string)`

SetName sets Name field to given value.


### GetCrossAppAccessEnabled

`func (o *CrossAppAccessClient) GetCrossAppAccessEnabled() bool`

GetCrossAppAccessEnabled returns the CrossAppAccessEnabled field if non-nil, zero value otherwise.

### GetCrossAppAccessEnabledOk

`func (o *CrossAppAccessClient) GetCrossAppAccessEnabledOk() (*bool, bool)`

GetCrossAppAccessEnabledOk returns a tuple with the CrossAppAccessEnabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCrossAppAccessEnabled

`func (o *CrossAppAccessClient) SetCrossAppAccessEnabled(v bool)`

SetCrossAppAccessEnabled sets CrossAppAccessEnabled field to given value.


### GetIdJagRedemptionEnabled

`func (o *CrossAppAccessClient) GetIdJagRedemptionEnabled() bool`

GetIdJagRedemptionEnabled returns the IdJagRedemptionEnabled field if non-nil, zero value otherwise.

### GetIdJagRedemptionEnabledOk

`func (o *CrossAppAccessClient) GetIdJagRedemptionEnabledOk() (*bool, bool)`

GetIdJagRedemptionEnabledOk returns a tuple with the IdJagRedemptionEnabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIdJagRedemptionEnabled

`func (o *CrossAppAccessClient) SetIdJagRedemptionEnabled(v bool)`

SetIdJagRedemptionEnabled sets IdJagRedemptionEnabled field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


